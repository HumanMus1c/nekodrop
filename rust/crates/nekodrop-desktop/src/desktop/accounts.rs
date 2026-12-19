use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use nekodrop_core::{
    appleid::{AppleIdSession, AppleIdentity, MacImport, MacImportError, SignInResult},
    identity::{country_code_for_region, import_contacts_vcf},
    modules::{load_enabled_modules, ModuleSettingsStore, Modules},
    xiaomi_account::XiaomiLyraAccountManager as Lyra,
};
use nekodrop_win_platform::dpapi::WinDpapiCipher;
use std::{
    path::{Path, PathBuf},
    process::Stdio,
};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines},
    process::{Child, ChildStdout, Command},
    sync::Mutex as AsyncMutex,
};
struct Login {
    child: Child,
    lines: Lines<BufReader<ChildStdout>>,
    email: String,
}
#[derive(Default)]
pub(super) struct Accounts {
    apple: AsyncMutex<Option<Login>>,
    pub(super) xiaomi: AsyncMutex<Option<tokio::task::JoinHandle<Result<String, String>>>>,
}
fn country() -> &'static str {
    let mut locale = [0u16; 85];
    let n = unsafe {
        windows_sys::Win32::Globalization::GetUserDefaultLocaleName(
            locale.as_mut_ptr(),
            locale.len() as i32,
        )
    };
    let name = String::from_utf16_lossy(&locale[..n.saturating_sub(1).max(0) as usize]);
    country_code_for_region(name.rsplit('-').next().unwrap_or_default())
}
fn adi() -> Result<PathBuf, String> {
    Ok(
        PathBuf::from(std::env::var_os("ProgramData").ok_or("ProgramData not set")?)
            .join("Apple Computer/iTunes/adi"),
    )
}
pub(super) fn apple() -> Value {
    let out = AppleIdentity::default_out_dir();
    let signed = AppleIdentity::present(&out);
    json!({"phase":if signed{"signed_in"}else{"signed_out"},"signedIn":signed,
        "email":AppleIdentity::account(&out),"name":AppleIdentity::source(&out),
        "hasLocalState":out.is_dir() || std::env::var_os("LOCALAPPDATA").is_some_and(|p|PathBuf::from(p).join("WirDrop/device.txt").is_file()),
        "expires":AppleIdentity::certificate_until_epoch(&out),"contactsCount":AppleIdentity::contact_count(&out),"error":"","busy":false,
        "adiProvisioned":adi().is_ok_and(|path|path.exists())})
}
pub(super) fn xiaomi() -> Value {
    let account = Lyra::try_load();
    json!({"phase":if account.is_some(){"signed_in"}else{"idle"},"signedIn":account.is_some(),
    "qrDataUrl":null,"userId":account.as_ref().map(|v|v.uid()).unwrap_or_default(),"nickname":"","error":""})
}
fn plus_active(plugins: &Path, enabled: bool) -> bool {
    enabled
        && load_enabled_modules(&plugins.with_file_name("modules.json")).has(Modules::APPLE_ID_PLUS)
}

const APP_PASSWORD_MODULE: &str = "appleidplus";
const APP_PASSWORD_KEY: &str = "contactsAppPassword";

fn clean_app_password(value: &str) -> Option<&str> {
    let value = value.trim();
    (!value.is_empty() && value.len() <= 128 && !value.chars().any(char::is_control))
        .then_some(value)
}

fn required<'a>(v: &'a Value, k: &str) -> Result<&'a str, String> {
    v[k].as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("{k} required"))
}
impl Desktop {
    fn account_patch(&self, patch: &Value) -> Reply {
        self.core.update_settings(patch).map_err(err)?;
        Ok(json!({"saved":true}))
    }
    fn helper(&self, mode: &str) -> Result<Command, String> {
        let settings = self.core.settings().map_err(err)?;
        let plus = plus_active(&self.core.paths().plugins, settings.apple_id_plus_on);
        let (folder, name) = if plus {
            ("appleid-plus", "appleid-plus.exe")
        } else {
            ("appleid", "appleid.exe")
        };
        let exe = std::env::current_exe()
            .map_err(err)?
            .with_file_name(folder)
            .join(name);
        if !exe.is_file() {
            return Err(L::t("aid.noTool"));
        }
        let out = AppleIdentity::default_out_dir();
        std::fs::create_dir_all(&out).map_err(err)?;
        let mut command = Command::new(&exe);
        command
            .arg(mode)
            .current_dir(exe.parent().unwrap())
            .creation_flags(0x08000000)
            .kill_on_drop(true)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .env("APPLEID_OUT", &out)
            .env("APPLEID_LOG", out.join("appleid.log"))
            .env("APPLEID_CC", country())
            .env("APPLEID_LANG", &settings.language)
            .env(
                "APPLEID_PLUS_NO_HEADER_FALLBACK",
                if plus && settings.apple_id_plus_no_header_fallback {
                    "1"
                } else {
                    "0"
                },
            )
            .env(
                "APPLEID_PLUS_APP_PASSWORD_CONTACTS",
                if plus && settings.apple_id_plus_app_password_contacts {
                    "1"
                } else {
                    "0"
                },
            );
        for (key, value) in [
            ("APPLEID_CLIENT_INFO", &settings.apple_id_client_info),
            ("APPLEID_USER_AGENT", &settings.apple_id_user_agent),
        ] {
            if let Some(v) = AppleIdSession::clean_header(Some(value)) {
                command.env(key, v);
            }
        }
        Ok(command)
    }
    async fn apple_login(&self, a: &Value, new: bool) -> Reply {
        let mut session = self.accounts.apple.lock().await;
        let (mut login, input) = if new {
            session.take();
            let email = required(a, "email")?.trim().to_owned();
            let password = required(a, "password")?;
            let mut child = self
                .helper("--json")?
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .map_err(err)?;
            let lines = BufReader::new(child.stdout.take().ok_or("missing output pipe")?).lines();
            let input = json!({"email":email,"password":password,"model":"MacBookPro18,3"});
            (
                Login {
                    child,
                    lines,
                    email,
                },
                input,
            )
        } else {
            let code = required(a, "code")?;
            (
                session.take().ok_or("sign-in expired")?,
                json!({"code":code}),
            )
        };
        let pipe = login.child.stdin.as_mut().ok_or("missing input pipe")?;
        pipe.write_all(format!("{input}\n").as_bytes())
            .await
            .map_err(err)?;
        pipe.flush().await.map_err(err)?;
        let mut result = SignInResult::err(L::t("aid.ended"));
        while let Some(line) = login.lines.next_line().await.map_err(err)? {
            let Some((event, msg)) = AppleIdSession::parse_sign_in_event(&line) else {
                continue;
            };
            match event.as_str() {
                "need_code" => {
                    let mut dto = apple();
                    dto["phase"] = json!("needs_2fa");
                    dto["email"] = json!(login.email);
                    *session = Some(login);
                    return Ok(dto);
                }
                "done" => result = SignInResult::ok(),
                "later" => result = SignInResult::pending(),
                "error" => {
                    result = SignInResult::err(
                        msg["msg"]
                            .as_str()
                            .map(str::to_owned)
                            .unwrap_or_else(|| L::t("aid.ended")),
                    )
                }
                _ => {}
            }
        }
        let code = login.child.wait().await.map_err(err)?.code().unwrap_or(-1);
        let s = self.core.settings().map_err(err)?;
        let result = AppleIdSession::complete_sign_in(
            &AppleIdentity::default_out_dir(),
            &login.email,
            result,
            code,
            Some(&s.apple_id_client_info),
            Some(&s.apple_id_user_agent),
        );
        if let Some(error) = result.failure {
            return Err(error);
        }
        self.account_patch(&json!({"AppleIdOn":true}))?;
        let mut dto = apple();
        if result.pending {
            dto["phase"] = json!("signing_in");
        }
        Ok(dto)
    }
    fn app_password_store(&self) -> ModuleSettingsStore {
        ModuleSettingsStore::new(self.core.paths().settings.with_file_name("module-settings"))
    }

    fn load_saved_app_password(&self) -> Option<String> {
        self.app_password_store()
            .load(APP_PASSWORD_MODULE, &WinDpapiCipher)
            .get(APP_PASSWORD_KEY)
            .and_then(|value| clean_app_password(value).map(str::to_owned))
    }

    fn save_saved_app_password(&self, password: &str) -> Result<(), String> {
        self.app_password_store()
            .save(
                APP_PASSWORD_MODULE,
                APP_PASSWORD_KEY,
                password,
                true,
                &WinDpapiCipher,
            )
            .map_err(|e| format!("{}: {e}", L::t("aid.plusContactKeySaveFailed")))
    }

    pub(super) fn clear_saved_app_password(&self) {
        let _ = self
            .app_password_store()
            .remove(APP_PASSWORD_MODULE, APP_PASSWORD_KEY);
    }

    async fn sync_app_password_contacts(&self, email: &str, password: &str) -> Result<(), String> {
        let mut child = self
            .helper("--contacts-app-password")?
            .stdin(Stdio::piped())
            .spawn()
            .map_err(err)?;
        let mut stdin = child.stdin.take().ok_or("missing contacts input pipe")?;
        stdin
            .write_all(format!("{}\n", json!({"email":email,"password":password})).as_bytes())
            .await
            .map_err(err)?;
        drop(stdin);
        let status = tokio::time::timeout(Duration::from_secs(180), child.wait())
            .await
            .map_err(|_| "contacts timeout")?
            .map_err(err)?;
        if status.success() {
            Ok(())
        } else {
            Err("CardDAV helper failed".into())
        }
    }

    pub(super) async fn account_action(&self, cmd: &str, a: &Value) -> Reply {
        let out = AppleIdentity::default_out_dir();
        match cmd {
            "appleid_cancel" => {
                self.accounts.apple.lock().await.take();
                Ok(Value::Null)
            }
            "appleid_status" => {
                let settings = self.core.settings().map_err(err)?;
                let mut status = apple();
                status["plusNoHeaderFallback"] = json!(settings.apple_id_plus_no_header_fallback);
                status["plusAppPasswordContacts"] =
                    json!(settings.apple_id_plus_app_password_contacts);
                let plus_enabled =
                    plus_active(&self.core.paths().plugins, settings.apple_id_plus_on);
                status["plusEnabled"] = json!(plus_enabled);
                status["plusHasAppPassword"] = json!(
                    plus_enabled
                        && settings.apple_id_plus_app_password_contacts
                        && self.load_saved_app_password().is_some()
                );
                Ok(status)
            }
            "appleid_save_app_password" => {
                let settings = self.core.settings().map_err(err)?;
                if !plus_active(&self.core.paths().plugins, settings.apple_id_plus_on)
                    || !settings.apple_id_plus_app_password_contacts
                {
                    return Err(L::t("aid.plusContactKeyNeeded"));
                }
                let password = clean_app_password(a["password"].as_str().unwrap_or_default())
                    .ok_or_else(|| L::t("aid.plusContactKeyInvalid"))?;
                self.save_saved_app_password(password)?;
                Ok(Value::Null)
            }
            "appleid_clear_app_password" => {
                self.clear_saved_app_password();
                Ok(Value::Null)
            }
            "appleid_sign_in" | "appleid_submit_2fa" => tokio::time::timeout(
                Duration::from_secs(600),
                self.apple_login(a, cmd == "appleid_sign_in"),
            )
            .await
            .map_err(|_| L::t("aid.ended"))?,
            "appleid_sign_out" => {
                let mut writer = self.accounts.apple.lock().await;
                writer.take();
                let local = std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA not set")?;
                AppleIdSession::sign_out(&out, Path::new(&local));
                self.clear_saved_app_password();
                self.account_patch(&json!({"AppleIdOn":false}))
            }
            "appleid_reset_adi" => {
                AppleIdSession::move_stale_adi(&adi()?);
                Ok(Value::Null)
            }
            "appleid_refresh" | "appleid_auto_refresh" => {
                let writer = self
                    .accounts
                    .apple
                    .try_lock()
                    .map_err(|_| L::t("aid.ended"))?;
                if writer.is_some() {
                    return Err(L::t("aid.ended"));
                }
                if AppleIdentity::source(&out) != "appleid"
                    || (cmd == "appleid_auto_refresh"
                        && !self.core.settings().map_err(err)?.apple_id_on)
                {
                    return Ok(apple());
                }
                let settings = self.core.settings().map_err(err)?;
                let app_password_contacts = settings.apple_id_plus_app_password_contacts
                    && plus_active(&self.core.paths().plugins, settings.apple_id_plus_on);
                let supplied_password = match a.get("password") {
                    Some(Value::String(value)) => Some(
                        clean_app_password(value)
                            .ok_or_else(|| L::t("aid.plusContactKeyInvalid"))?
                            .to_owned(),
                    ),
                    _ => None,
                };
                let contact_password = if app_password_contacts && cmd == "appleid_refresh" {
                    Some(match supplied_password.clone() {
                        Some(password) => password,
                        None => self
                            .load_saved_app_password()
                            .ok_or_else(|| L::t("aid.plusContactKeyNeeded"))?,
                    })
                } else {
                    None
                };
                if !self
                    .helper("--refresh")?
                    .status()
                    .await
                    .map_err(err)?
                    .success()
                {
                    return Err(L::t("aid.ended"));
                }
                if app_password_contacts {
                    if let Some(password) = contact_password {
                        let email = AppleIdentity::account(&out);
                        if email.is_empty()
                            || self
                                .sync_app_password_contacts(&email, &password)
                                .await
                                .is_err()
                        {
                            // Identity renewal succeeded and still needs to be published to the receiver.
                            let mut status = apple();
                            status["contactsError"] = json!(L::t("aid.plusContactsFailed"));
                            return Ok(status);
                        }
                        if supplied_password.is_some() {
                            if let Err(error) = self.save_saved_app_password(&password) {
                                let mut status = apple();
                                status["contactsError"] = json!(error);
                                return Ok(status);
                            }
                        }
                    }
                } else {
                    let _ = self.helper("--contacts")?.status().await;
                }
                Ok(apple())
            }
            "appleid_import_contacts_vcf" => {
                let Some(file) = rfd::AsyncFileDialog::new()
                    .add_filter("vCard", &["vcf"])
                    .pick_file()
                    .await
                else {
                    return Ok(json!(0));
                };
                let writer=self.accounts.apple.try_lock().map_err(|_|L::t("aid.ended"))?;
                if writer.is_some(){return Err(L::t("aid.ended"))}
                Ok(json!(import_contacts_vcf(
                    file.path(),
                    &AppleIdentity::dir(&out),
                    country()
                )
                .map_err(err)?))
            }
            "appleid_export_log" => {
                let Some(file) = rfd::AsyncFileDialog::new()
                    .set_file_name("nekodrop-appleid-log.txt")
                    .save_file()
                    .await
                else {
                    return Ok(Value::Null);
                };
                AppleIdSession::export_log(&out, file.path()).map_err(err)?;
                Ok(json!(file.path()))
            }
            "mac_import_scan" => {
                let mut hits = Vec::new();
                if let Some(home) = std::env::var_os("USERPROFILE") {
                    for sub in ["Downloads", "Desktop", "Documents"] {
                        let folder = PathBuf::from(&home).join(sub);
                        for item in std::fs::read_dir(folder).into_iter().flatten().flatten() {
                            let p = item.path();
                            if [
                                MacImport::CERTIFICATE_FILE,
                                MacImport::KEY_FILE,
                                MacImport::RECORD_FILE,
                            ]
                            .iter()
                            .all(|f| p.join(f).is_file())
                            {
                                hits.push(json!({"path":p,"name":item.file_name().to_string_lossy(),"source":sub,"modified":"","contacts":0,"valid":true}));
                            }
                        }
                    }
                }
                Ok(json!(hits))
            }
            "mac_import_apply" => {
                let writer=self.accounts.apple.try_lock().map_err(|_|L::t("aid.ended"))?;
                if writer.is_some(){return Err(L::t("aid.ended"))}
                let result = MacImport::import(
                    Path::new(required(a, "path")?),
                    &out,
                    a["passphrase"].as_str().filter(|v| !v.is_empty()),
                    a["contacts"]
                        .as_str()
                        .filter(|v| !v.is_empty())
                        .map(Path::new),
                    country(),
                );
                if result.error != MacImportError::None {
                    return Err(format!(
                        "{:?}: {}",
                        result.error,
                        result.missing_file.unwrap_or_default()
                    ));
                }
                self.account_patch(&json!({"AppleIdOn":true}))
            }
            "xiaomi_lyra_start_qr_login" | "xiaomi_lyra_poll_login"
                if !self.core.module_enabled(nekodrop_core::modules::Modules::XIAOMI) => {
                if let Some(task) = self.accounts.xiaomi.lock().await.take() {
                    task.abort();
                }
                Err(L::t("mx.err.notInstalled"))
            }
            "xiaomi_lyra_start_qr_login" => {
                let mut slot = self.accounts.xiaomi.lock().await;
                if let Some(task) = slot.take() {
                    task.abort();
                }
                let login = Lyra::begin_qr_login().await?;
                let bytes = tokio::fs::read(&login.image_path).await.map_err(err)?;
                *slot = Some(tokio::spawn(async move {
                    login.wait().await.map(|v| v.uid().to_owned())
                }));
                Ok(
                    json!({"phase":"waiting_scan","qrDataUrl":format!("data:image/png;base64,{}",STANDARD.encode(bytes)),
                    "userId":"","nickname":"","error":""}),
                )
            }
            "xiaomi_lyra_poll_login" => {
                let mut slot = self.accounts.xiaomi.lock().await;
                if slot.as_ref().is_some_and(|job| !job.is_finished()) {
                    return Ok(
                        json!({"phase":"waiting_scan","qrDataUrl":null,"userId":"","nickname":"","error":""}),
                    );
                }
                if let Some(task) = slot.take() {
                    task.await.map_err(err)??;
                    self.account_patch(&json!({"XiaomiShareOn":true}))?;
                }
                Ok(xiaomi())
            }
            "xiaomi_lyra_logout" => {
                let mut slot = self.accounts.xiaomi.lock().await;
                if let Some(task) = slot.take() {
                    task.abort();
                    let _ = task.await;
                }
                Lyra::sign_out();
                Ok(Value::Null)
            }
            "xiaomi_lyra_status" => Ok(xiaomi()),
            _ => Err("unknown account action".into()),
        }
    }
}

# Apple ID Plus：调研与实现边界

状态：Windows WebView2/FIDO 隔离原型已通过离线测试，并完成真实账户的 FIDO 登录、非 FIDO 短信验证码阶段与 AirDrop 证书签发验证；核心已接入默认关闭的内置 `appleidplus` 账户模块，工具链已构建、本地化并保留标准 SMS/设备码回退，尚待在主界面完成端到端验证。基线：`upstream/main` `fbe4051`（上游最新已到 `19b3ea9`，提交前需重新对齐）。

原型代码：`plugins/apple-id-plus/auth/`；构建准备脚本：`scripts/prepare-appleid-plus.py`；本地交互测试：`scripts/test-appleid-plus.ps1`；内置模块：`app/client/modules/appleidplus/`。

## Windows 原生桌面设置

- 在插件商店安装 Apple ID Plus 时，确认后将随包的 Apple Root CA（指纹 `611e5b662c593a08ff58d14ae22452d198df6c60`）加入 `LocalMachine\Root`，供 WebView2 验证 TLS。它影响该电脑的所有用户；不会忽略 TLS 错误。移除模块或卸载时只删除安装器记录为自己导入的根。装好后 Plus 登录仍默认关闭。旧版本已装 Plus 但没有信任此根时，可在商店移除后重新安装；自动升级不会替已有用户同意新增的整机信任。
- **禁用请求头回退**：无自定义请求头时使用 iCloud 15.11；跳过此前保存的回退配置，不再转到其他客户端配置。同一配置内的网络重试与短信、设备验证码、FIDO 流程不变。不能解决首次请求就返回的 `-22410`。
- **使用应用专用密码读取联系人**：启用后，登录不再申请联系人 token，自动刷新也不会用缓存 token 读通讯录。密码通过 Windows DPAPI 按当前 Windows 用户加密保存，可在 Apple ID 设置中保存、更新或清除；手动点 **刷新身份** 时用当前登录账户的应用专用密码读取 CardDAV，失败保留旧联系人，不改变 AirDrop 身份和续期的凭据。关闭此选项、退出登录或移除 Plus 时清除已保存密码；关闭后使用原有的登录 token，若之前没取得 token，可重新登录。

## 目标

对齐核心 Apple ID 的 AirDrop 身份、续期、退出和联系人能力，支持开启实体安全密钥（FIDO）或 iCloud 高级数据保护（ADP）的账户。不要求用户关闭这些保护；不将 iCloud 加密数据解密作为目标。

## 已核实的实现

### nekodrop

- `app/NekoDrop.Core/Identity/AppleIdentity.cs`：核心身份至少需要 `certificate.der`、`key.pk8.der`、`validation_record.cms`；写入通过 `AppleIdentity.Writer` 协调。
- `app/client/AppleIdSession.cs`：负责 helper 登录、刷新、退出及日志导出；目前使用 `appleid.exe`。`-22410` 也可能由旧 ADI 引起，不能仅凭错误码判断账户启用了 ADP/FIDO。
- `scripts/fetch-deps.ps1`：WirDrop 固定于 `7c5308ca7fb9ee3d375e4c4ca93f7f9d6a7542a6`。其 `crates/appleid/src/aidc.rs` 使用 GSA 应用令牌获取 AirDrop 证书及验证记录。PET、App Store 登录态或浏览器 cookie 不能直接视为这些材料。
- `docs/PLUGINS.md`：第三方 API 3 仅支持 `transport`/`integration`，没有账户身份写入权限。AppContainer 不允许插件直接写核心身份目录。因此不能只打包一个账户 manifest 就宣称已集成。

### fdkevin0/ipatool

参考分支：[feat/security-key-login](https://github.com/fdkevin0/ipatool/tree/8f2c2d4838e695678e8d415699d2f4d0d4c541a2)。不是默认 main 分支。

`internal/securitykey/securitykey.go` 的路径为：

1. 进行 GSA 认证，获得二次验证上下文。
2. GET `https://gsa.apple.com/auth` 建立验证会话。
3. GET `/auth/verify/security/key`，读取 `fsaChallenge`。
4. 校验 RP ID 为 `apple.com`、挑战及 credential ID 的编码和长度。
5. 请求硬件安全密钥 assertion，校验 RP hash、用户在场标志及 credential allowlist。
6. POST assertion，随后重新执行 SRP 获取 PET；HTTP 200 不代表已有可用会话。

该分支的硬件后端是 macOS/libfido2。它补齐的是 **GSA 的安全密钥二次验证**，并非绕过 GSA，也没有证明能解决 ADP 账户在初始认证阶段被拒绝的问题。Windows 后端和 AirDrop 应用令牌获取还需要单独验证。

其他对照：

- [XcodesApp PR #617](https://github.com/XcodesOrg/XcodesApp/pull/617)：安全密钥认证及 libfido2 路径。
- [FindMyFlipper PR #145](https://github.com/MatthewKuKanich/FindMyFlipper/pull/145)：Python/FIDO 的 GSA 实验实现；PR 不是产品支持承诺。
- [Apple：如何开启高级数据保护](https://support.apple.com/108756)：Windows 客户端版本要求包括 iCloud for Windows 14.1 或更新版本，不提供 AirDrop 身份令牌交换协议。
- nekodrop [#89](https://github.com/zheznanohana/nekodrop/issues/89)、[#98](https://github.com/zheznanohana/nekodrop/issues/98)：现有需求与失败报告。

## 实现边界与后续验证

### 1. 先证明认证链路

将失败分类为初始 GSA 拒绝、安全密钥二次验证、应用令牌获取、证书签发、联系人同步。不把这些阶段混为“登录失败”。

- 能获得 FIDO challenge：移植严格校验和取消/超时语义，评估 Windows WebAuthn 或 libfido2 后端及 AppContainer 兼容性。
- 初始阶段即被拒绝：研究最新版 iCloud for Windows 的受支持登录路径。不能假设改 User-Agent、浏览器登录或 ipatool PET 可以解决。
- 只有获得核心所需的证书、私钥和验证记录，并验证其一致性，才算 AirDrop 身份创建成功。

### 2. 最小、受限的账户提供者扩展

协议名称与版本需在实现前确定，不提前加入未经实现的权限：

- 插件只管理自身认证会话；不获得任意核心文件读写或其他提供者令牌读取权限。
- 核心通过显式用户操作选择提供者，并承接身份提交、验证及切换；后台插件不能静默覆盖现有身份。
- 身份材料设置大小和格式上限，验证证书/私钥匹配、有效期、CMS 签名及账户绑定；不能只检查文件存在。
- 核心持有 Writer 锁，以暂存目录加回滚的方式提交完整身份；失败或取消保留原身份。
- 明确刷新、注销、卸载及提供者停用行为。注销仅清除当前提供者所属会话，不误删其他 Apple 应用状态。
- 密钥和会话使用适当的 Windows 用户级保护；不得进入日志、命令行、普通设置项或诊断报告。

### 3. 验证矩阵

- 普通账户、安全密钥账户、ADP 账户、同时开启两者的账户。
- 取消、超时、拔出安全密钥、错误 PIN、网络中断及服务端协议变化。
- 非法 RP、超大挑战、非 allowlist credential、缺少用户在场标志。
- 证书/私钥不匹配、过期身份、不完整材料、恶意路径、并发刷新和切换失败回滚。
- 核心原有 Apple ID 流程不回归；真实 AirDrop 联系人模式收发与续期验证。

## 下一步验证与可选材料

优先验证 FIDO，不以 iCloud for Windows 研究材料作为前置。用户可自行选择在测试时临时关闭 ADP、保持安全密钥开启，隔离验证 FIDO；测试后恢复 ADP。先确认 Windows 对话框、取消和安全密钥验证，再确认应用令牌及 AirDrop 身份签发。离线测试不能替代这些真实账户验证。

若开启 ADP 后仍在初始 GSA 阶段被拒绝，再需要最新版 iCloud for Windows 的安装包或合法安装目录路径及确切版本，以研究现代认证路径。先做离线文件与接口检查，不自动运行安装器或更改现有 iCloud 状态。

不需要账户密码、安全密钥 PIN、恢复密钥、cookie、会话数据库或未经脱敏的网络抓包。真实账户验证另行由用户参与授权。

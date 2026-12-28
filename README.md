# 模型检测

[Codex Proxy RS](https://github.com/zyycn/codex-proxy-rs) 的模型指纹插件，参照 [Dubias](https://github.com/Ikaleio/dubias) 改造。它通过模型生成数字时的分布特征，给出候选模型、模型家族和参考库内概率，替换原来的糖果题与自定义题库。

## 使用

在宿主插件管理中安装构建后的插件包，打开「模型检测」，选择计量 Key、请求模型和账号，点击「开始指纹检测」。账号必须属于所选 Key 的分组。仅支持宿主的 OpenAI 账号和 Responses 请求。

每个账号进行三组独立采样，每组要求模型生成 292–332 个、范围为 1–355 的整数。提示词由 Dubias 随机生成，使用其原版特征提取、排序、重排与校准算法。参考库和检测器随二进制打包，运行时不会将模型回答或 Key 发送给第三方评分服务。请求经宿主链路执行，模型映射和中间件配置会影响结果。

检测在后台运行，刷新页面后可继续查看进度。最多并行检测三个账号；同一账号的三组采样依次执行。每次请求最长 150 秒，一轮采样上限 470 秒。后台剩余预算不足 490 秒时，账号留待下一轮处理。点击停止后不再开始新账号，当前账号的一轮采样会完成。宿主通常每 30 秒调用一次维护处理。

点击账号的历史色块可查看候选模型前五名、排序分数、参考库内概率、有效样本数、参考库版本，以及每组的提示词、回答、响应自报模型和请求 ID。每个账号最多保留最近 20 轮；达到宿主单条记录的 256 KiB 上限时会提前移除最旧记录。

## 如何理解结果

- **已识别**：产生了候选排序。详情区分完整三组评分与部分采样排序，部分采样不提供校准概率。
- **无法识别**：回答数字不足，或序列不符合参考模型的采样特征，不生成排名。
- **错误**：三次请求全部失败，或本地检测器无法加载。

置信度是**参考库内的闭集概率**，仅比较库中已收录的模型，不能证明模型身份，也不能排除未知模型。响应中的模型名属于接口自报信息。推理强度、提示词处理、账号状态和上游配置都会影响结果。默认不指定推理强度。

保留原插件标识 `shiceai.intelligence-check`，便于在已有安装上替换。旧版题库不再读取或编辑，待运行的旧答题任务会跳过。旧结果仍可查看账号、时间和请求信息，详情标记为「旧版智力检测记录」，不参与指纹评分。

## 构建与验证

GitHub Actions 的 `CI` 会在推送到 `main` 或提交 PR 时执行检查、编译和打包，也可在 Actions → CI → Run workflow 手动触发。成功后下载 `ci-plugin-x86_64-unknown-linux-gnu` 制品，解压后可获得安装包和 SHA-256 校验文件。CI 与发布包均使用 Ubuntu 22.04 构建，安装环境需要 glibc 2.34 及以上。

需要 Rust 1.99.1、Node.js 24、pnpm（版本见 `frontend/package.json`）。

```bash
cargo fmt --manifest-path backend/Cargo.toml --check
RUST_MIN_STACK=16777216 cargo clippy --manifest-path backend/Cargo.toml --all-targets --locked -- -D warnings
RUST_MIN_STACK=16777216 cargo test --manifest-path backend/Cargo.toml --locked
pnpm --dir frontend install --frozen-lockfile
pnpm --dir frontend lint
pnpm --dir frontend typecheck
pnpm --dir frontend test
pnpm --dir frontend build
```

`pnpm --dir frontend dev` 启动模拟预览，不调用真实模型。宿主要求 `>=3.70.0, <4.0.0`，构建目标为 Linux。

SDK 与打包工具固定到宿主 v3.70.0 的同一提交，使用 RPC 协议 9。先安装对应的 `cpr-plugin`，再构建安装包，输出位于 `dist/`：

```bash
cargo install --locked --git https://github.com/zyycn/codex-proxy-rs.git --rev e110812fe1b6726459ce709ec11e7cb4f59c9643 codex-proxy-plugin-cli
bash scripts/package x86_64-unknown-linux-gnu
```

旧包的 `package.protocolVersion` 为 7 时，v3.70.0 会报 `package_unloadable`。请安装重新编译和打包的版本；仅修改清单中的协议号不能更新二进制的通信协议。

## 来源与许可

工程使用 [Apache-2.0](LICENSE)。Dubias 检测核心与参考数据来自提交 `567fb2bf8c381a30f5871a7311babc1530cb7492`，其代码使用 MIT 许可，保留于 [backend/vendor/lmfpd/LICENSE](backend/vendor/lmfpd/LICENSE)。离线适配范围见 [UPSTREAM.md](backend/vendor/lmfpd/UPSTREAM.md)。参考数据随源码固定，更新时须同步替换匹配的参考库和检测器，并验证兼容性。

页面路由为 `model-check`，显示名称为「模型检测」。账号列表展示宿主套餐类型。历史颜色按请求模型名与首选候选模型 ID 精确比较：一致绿色、不一致红色，无法识别、请求失败和旧版记录灰色；别名不自动合并。

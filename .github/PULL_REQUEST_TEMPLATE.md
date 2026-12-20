## 变更摘要
简述本次 PR 解决的问题或新增的功能。

## 安全与验证清单
- [ ] 已运行 `cargo fmt --all -- --check`
- [ ] 已运行 `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] 已运行 `cargo test -p rainy75-core` 且全部通过
- [ ] 未在自动化测试中引入任何会向真实键盘 Flash 写入或触发重置/Bootloader 的操作
- [ ] 如涉及 `unsafe` Win32 FFI 或 HID 写事务，已复核缓冲区边界与 `transport_barrier` 逻辑

# 中文 VC 与 3DFC v1

勾选中文 VC 菜单并重新导出 CIA。旧安装包不会因升级打包器而自动更新。仅支持已识别的 GB/GBC、NES/FDS（含下载游玩）和 SNES 模板；不支持的代码版本会明确拒绝，不猜测地址。

VC 没有 libctru 或 Citro2D。这里用独立的 ARM11 加载器实现 [3DFC v1 文件协议](https://github.com/frilxy/3ds-font-cache/blob/main/docs/format.md)，不是直接链接 3DSX 库。预留 `0x410000` 字节预算（联机 GB/GBC 从线性池预留），用单份线性内存读取或解压，先保存未重定位的 `CFNT`，再由 VC 的 ResFont 处理。不会修改全局共享字体。

## 存储和诊断

- `sdmc:/3ds/3dfc/cache/zh-Hans.3dfc`：32 字节小端头，核对版本、简中字体标题、长度、CRC32 和字体结构。首次提取需要能访问本机 `cbf_zh-Hans-CN.bcfnt.lz`。临时文件 `.tmp` 刷新并回读验证后替换，正式文件缺失时可恢复 `.bak`。不要分发本机字体缓存。
- `sdmc:/3ds/3dfc/logs/nsui-vc.log`：所有中文 VC 共用的精简诊断记录，使用固定宽度字段，读取时去掉两侧空格。`cache`、`title` 为加载结果或打开错误码，`alloc` 为内存申请结果，`bytes` 为字库长度，`save` 为写入结果，`source` 为最终来源。`last_rc` 仅供辅助，格式错误时也可能是零。`U+8FDB`（进）、`U+5355`（单）为候选字库字形索引，`0x0000FFFF` 表示未找到。无日志时先检查是否重新打包以及 SD 是否可写。
- `source=title` 且 `save=ok` 后再次运行通常为 `source=cache`。`cache=unsupported` 表示保护未来格式，当前只在内存使用本机字库。`source=system` 时共享字体可能缺字。旧 NSC1 根目录文件留给旧程序使用。

## 维护与验证

运行 `sh crates/nsui-core/src/vc/cn_font/build.sh` 编译 ARM 入口和 Thumb 代码（Clang、LLD；Zig CC 包装器需 `TARGET=thumb-freestanding-eabi`）。链接器限制 4112 字节。Rust 导出器在数据页预填 CRC 表、路径和诊断字段；修改 `State` 或枚举顺序时两侧必须同步。运行 `cargo test --workspace` 后用 `bash scripts/build-wasm.sh` 同步前端引擎。

回归时使用隔离 SD：先用空缓存和本机字体测试创建，再让 3dsDL 读取；反向只提供 3dsDL 的缓存，确认 VC 不再挂载字体标题。另测损坏 CRC、错误 Title ID、截断文件、备份恢复、未来格式保护和缺失时回退。模拟器截图不代替实机验证。

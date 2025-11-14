# 项目运行说明

## 运行 ws_demo 模块

1. 确保已安装 Rust 开发环境。
   - 如果未安装，请访问 [Rust 官网](https://www.rust-lang.org/) 并按照说明安装。

2. 打开终端，进入项目根目录：

   ```bash
   cd rust_study
   ```

3. 使用以下命令运行 `ws_demo` 模块：

   ```bash
   cargo run --bin ws_demo
   ```

   - 该命令会启动 WebSocket 服务端和客户端。
   - 服务端监听地址为 `ws://127.0.0.1:9001`。
   - 客户端会连接服务端并发送消息，服务端收到后回显。

4. 查看终端输出，验证服务端和客户端的交互。

## 其他模块运行

根据模块名称替换 `ws_demo`，运行其他模块，例如：

```bash
cargo run --bin mqtt_demo
```
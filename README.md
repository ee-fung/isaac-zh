# isaac-zh

本工具是用Rust编写的命令行程序，让《以撒的结合：忏悔+》启动后显示中文。

## 用法

先到GitHub Releases下载对应平台的二进制文件。

把原始中文补丁压缩包解压到当前目录的zh目录，再执行：

```sh
isaac-zh "/path/to/The Binding of Isaac Rebirth"
```

命令会复制中文语言归档，并修改isaac-ng.exe中的默认语言编号。

可选的第二个参数用于覆盖zh目录的路径。

## 开发

安装Rust后执行以下命令生成构建产物：

```sh
cargo build --release
```

构建产物位于target/release目录。

## 原理

工具只做两件事：

- 修改isaac-ng.exe的默认语言编号
- 安装中文语言归档

旧补丁DLL和启动弹窗都不再需要。

## 许可

MIT，见[LICENSE](LICENSE)。

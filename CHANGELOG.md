# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-25

### Added

- 提供 Rust 命令行工具，支持指定《以撒的结合：忏悔+》游戏目录和可选的中文补丁目录。
- 安装中文语言归档，并修改 `isaac-ng.exe` 的默认语言编号，使游戏启动后显示中文。
- 校验可执行文件的语言特征，拒绝未知或存在重复匹配的文件；重复执行不会再次修改已补丁程序。
- 通过原子写入更新游戏程序和语言归档，避免写入中断留下不完整文件。

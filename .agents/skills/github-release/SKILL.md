---
name: github-release
description: Build, validate, commit, push, and publish a GitHub Release only when explicitly requested by the user.
---

# GitHub Release

- 仅在用户明确要求发布版本时执行。
- 检查当前分支、工作区、版本号、已有标签及历史 Release。
- 遵循项目现有版本规范，保持 Cargo.toml、Cargo.lock 和 Git 标签的版本一致。
- 执行必要的格式检查、Clippy、测试及 Release 构建，确保发布产物有效。
- 根据实际变更编写简洁的 Release Notes，说明新增功能、优化及修复。
- 提交本次发布相关变更并推送至 GitHub，不包含无关文件或用户的其他修改。
- 创建对应版本标签及 GitHub Release，上传经过验证的 Windows 可执行文件或发行包。
- 验证远程提交、版本标签、Release 页面及下载附件。
- 不覆盖已有版本，不强制推送，不在必要检查失败时发布。
- 完成后报告版本号、验证结果及 Release 链接。

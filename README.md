# Milu — WordPress Rust

基于 Laravel Rust 的独立 CMS 探索项目。继承 WordPress 的安装与扩展便利，借鉴 EmDash 的扩展隔离方向和 Ghost 的内容发布体验。不兼容 PHP 插件或主题代码。

## 实施计划

功能覆盖、实施顺序与验收标准见 [Milu 产品路线图](docs/ROADMAP.md)。

## 当前状态

当前已实现：

- 无需前端构建的浏览器安装页与管理界面，访问 `/admin`。
- 首次安装创建站点与唯一管理员，事务提交，安装后关闭创建入口。
- 会话登录、退出、登录限流及 CSRF 防护。
- 管理员文章分页、服务端搜索与全量统计，新建、修改、发布与撤回草稿。
- 文章版本冲突保护、回收站和恢复为草稿。
- 统一导航注册与 WordPress 官方 SVG 图标。
- 页面独立管理，分类与标签创建和内容关联。
- 草稿、待审核、私密、立即发布和 UTC 定时公开。
- SQLite 持久化，公开文章 API 仅返回发布时间已到的文章，最多 20 篇。

当前编辑器为纯文本，支持插入媒体 Markdown 链接，公开输出为 JSON API。媒体库支持图片/PDF 上传、搜索分页与名称/替代文本编辑，单文件最大 1MB，媒体 URL 公开可访问。缩略图生成、引用追踪、删除、富文本、主题渲染、隔离插件、备份恢复与一步安装分发包尚未实现。

## 本地开发

需要 Rust 1.99 或更新版本。

```sh
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate
cargo run -- serve
```

启动后访问 `http://localhost:8000/admin` 完成安装。项目未预置管理员密码。安装阶段应仅在可信本机环境操作；上线部署前需配置 HTTPS、生产环境与调试关闭。

接口：`/up`、`/api/version`、`/api/posts`。当前首页同样显示管理入口，后台资源编译进程序，不需要 Node.js。

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

目标是最终用户无需 Rust、Node.js 或独立数据库即可安装。当前是源码开发骨架，尚未达到一步安装交付状态。下一阶段完善媒体、内容预览、主题渲染，再验证隔离扩展机制。

基于 MIT 许可的 Laravel Rust 官方应用骨架，保留原始许可证。

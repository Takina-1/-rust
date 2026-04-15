# Rust 学习计划（细化版）

针对前端背景，每天2小时，12周入门到实战。

---

## 环境准备

**安装 Rust（国内镜像加速）：**

```bash
# 官网：https://www.rust-lang.org/tools/install
# 国内镜像：https://rsproxy.cn/
curl --proto '=https' --tlsv1.2 -sSf https://rsproxy.cn/rustup-init.sh | sh
```

**验证安装：**

```bash
rustc --version
cargo --version
```

**IDE 推荐：** VSCode + rust-analyzer 插件

---

## 第一阶段：基础语法（1-2周）

### 第1周：环境 + 入门

**学习内容：**

- 变量、数据类型、函数
- 控制流（if/loop/match）
- 所有权基础

**资料：**

- 《Rust程序设计语言》第一章：https://kaisery.github.io/trpl-zh-cn/ch01-00-getting-started.html
- Rust By Example 中文版：https://colobu.com/rust-by-example/

**练习：**

```bash
cargo new guessing_game
cd guessing_game
# 写一个猜数字游戏
```

**输出物：** 猜数字游戏（放GitHub）

---

### 第2周：所有权与借用（核心难点）

**学习内容：**

- 所有权规则（3条规则）
- 引用 & 借用
- 结构体基础

**资料：**

- 《Rust程序设计语言》第四章：https://kaisery.github.io/trpl-zh-cn/ch04-00-understanding-ownership.html
- Rustlings 练习（中文版）：https://github.com/rust-lang-cn/rustlings-cn

**练习：**

```bash
cargo install rustlings
rustlings watch  # 边学边练
```

**输出物：** 完成 Rustlings intro 部分

---

## 第二阶段：进阶特性（3-4周）

### 第3周：结构体、枚举、模式匹配

**学习内容：**

- struct / enum 定义
- impl 方法
- match 模式匹配
- Option / Result

**资料：**

- 《Rust程序设计语言》第5、6章：https://kaisery.github.io/trpl-zh-cn/ch05-00-structs.html

**练习：** 命令行 TODO 工具

```bash
cargo new todo-app --bin
cd todo-app
# 实现：添加、列表、完成、删除
```

**输出物：** CLI TODO 工具

---

### 第4周：泛型、特征、错误处理

**学习内容：**

- 泛型函数/结构体
- trait（类似接口）
- Box / Rc 智能指针
- ? 操作符错误传播

**资料：**

- 《Rust程序设计语言》第10章：https://kaisery.github.io/trpl-zh-cn/ch10-00-generics.html
- CSDN教程：https://blog.csdn.net/weixin_50964512/article/details/141786995

**输出物：** 重构 TODO 工具，加入错误处理

---

### 第5周：迭代器、闭包、函数式

**学习内容：**

- Iterator / map / filter / fold
- 闭包 |x| x + 1
- 链式调用

**资料：**

- Rust By Example 迭代器：https://colobu.com/rust-by-example/fn/closures.html

**练习：** 用函数式风格重写之前代码

---

### 第6周：生命周期 + 模块系统

**学习内容：**

- 生命周期标注
- 模块与可见性
- pub / mod

**资料：**

- 《Rust程序设计语言》第7章：https://kaisery.github.io/trpl-zh-cn/ch07-00-managing-growing-projects.html

---

## 第三阶段：异步编程（5-6周）

### 第7周：async/await + Tokio

**学习内容：**

- Future trait
- async/await 语法
- tokio 异步运行时

**资料：**

- Tokio 入门教程：https://blog.csdn.net/weixin_50964512/article/details/141786995
- 腾讯云Tokio深度剖析：https://cloud.tencent.com/developer/article/2618643

**练习：**

```toml
# Cargo.toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

**代码示例：**

```rust
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() {
    let handle = tokio::spawn(async {
        sleep(Duration::from_secs(1)).await;
        println!("异步任务完成");
    });
    handle.await.unwrap();
}
```

**输出物：** 并发任务调度器

---

### 第8周：Tokio 网络编程

**学习内容：**

- TCP/UDP 服务器
- tokio::spawn 并发
- 共享状态管理

**资料：**

- Tokio 教程：https://blog.csdn.net/a1091758887/article/details/131323432

**练习：** 做一个简单的 HTTP 服务器

---

## 第四阶段：Web开发实战（7-9周）

### 第9周：Web框架（Actix-web 或 Axum）

**资料：**

- Actix-web 入门：https://blog.csdn.net/xuejianxinokok/article/details/135702711
- Axum 路由教程：https://blog.csdn.net/weixin_43033268/article/details/150635829

**练习：**

```bash
cargo add actix-web
# 实现 REST API
```

**基础代码：**

```rust
use actix_web::{web, App, HttpServer, Responder};

#[get("/")]
async fn index() -> impl Responder {
    "Hello, Rust!"
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new().service(
            web::scope("/").route("/", web::get().to(index))
        )
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
```

---

### 第10周：数据库 + 项目

**资料：**

- SQLx 官方文档：https://github.com/launchbadge/sqlx

**练习：**

```bash
cargo add sqlx --features sqlite
# 实现 Todo API + SQLite
```

**输出物：** Todo API（Rust后端 + SQLite）

---

### 第11周：身份验证 + 前端对接

**学习内容：**

- JWT 身份验证
- 与前端（Vue/TS）联调

**资料：**

- Actix-web JWT 教程：https://www.codercto.com/a/37940.html

**输出物：** 带登录的完整应用

---

## 第五阶段：项目积累（10-12周+）

### 推荐项目（难度递进）

| 周   | 项目                | 技术栈                  | 说明                 |
|------|---------------------|-------------------------|----------------------|
| 10-11| 命令行翻译工具      | reqwest + async         | 证明会写工具         |
| 11-12| 个人博客后端        | Actix-web + SQLx        | 证明会Web开发        |
| 12+  | 图片压缩工具        | wasm-bindgen            | 转WebAssembly方向    |
| 12+  | 并发爬虫            | tokio + reqwest         | 证明并发能力         |

---

## 每周任务模板

```
周一~周五（每天1.5-2小时）：
  30分钟：看文档/教程（链接见上方）
  60分钟：敲代码练习
  30分钟：完成课后习题

周六（3-4小时）：
  完成综合性实战项目
  解决本周遗留问题

周日：休息或轻量复习
```

---

## 资源汇总表

| 内容                 | 链接                                                         |
|----------------------|--------------------------------------------------------------|
| Rust官方文档（中文） | https://kaisery.github.io/trpl-zh-cn/                        |
| Rust By Example      | https://colobu.com/rust-by-example/                          |
| Rustlings 中文版     | https://github.com/rust-lang-cn/rustlings-cn                  |
| Tokio 入门教程      | https://blog.csdn.net/weixin_50964512/article/details/141786995 |
| Actix-web 快速入门   | https://blog.csdn.net/xuejianxinokok/article/details/135702711 |
| Axum 路由教程        | https://blog.csdn.net/weixin_43033268/article/details/150635829 |
| Rust Web实战指南     | https://blog.csdn.net/gitblog_00635/article/details/141588317 |

---

## 关键提示

1. **所有权是难点** — 不要死记，去敲代码理解
2. **不要跳过练习** — 光学不练等于没学
3. **每周输出物** — 放GitHub，证明学习成果
4. **遇到问题** — 用 rustup doc 查官方文档
允许你直接在crate中用静态变量在运行时读取环境变量和.env文件。

## 示例

请确保你处于`lazy_env/examples`目录下，因为那里提供有.env文件。或者您也可以在当前工作目录下新建一个.env文件，然后把下面的内容复制粘贴进去。

```env
# .env
PARSE_ADDR=192.168.1.1:80
MUST_PROVIDE=provided
ORIGIN_NAME=114514
```

```rust
// main.rs
use std::net::SocketAddr;
use lazy_env::lazy_env;

lazy_env! {
    pub static ref PARSE_ADDR: SocketAddr = ([127, 0, 0, 1], 8080).into();
    pub static ref MUST_PROVIDE: String = panic!("MUST_PROVIDE is not provided");
    static ref USE_ALIAS(concat!("ORIGIN", "_", "NAME")): u32 = 123;
    static ref USE_DEFAULT: bool = true;
}

fn main() {
    env_logger::builder().is_test(true).init();

    if lazy_env::dotenvy::dotenv().is_err() {
        panic!(
            "Please ensure that your current working directory contains \
            a .env file in its recursive parent directories"
        );
    }

    assert_eq!(
        (&*PARSE_ADDR, &*MUST_PROVIDE, &*USE_ALIAS, &*USE_DEFAULT),
        (
            &SocketAddr::from(([192, 168, 1, 1], 80)),
            &"provided".to_string(),
            &114514,
            &true,
        )
    );
}

```
# Học Rust

## Mục tiêu

Kho lưu trữ này ghi lại quá trình học và thực hành Rust qua các dự án nhỏ. Mục tiêu là nắm kiến thức nền tảng, rèn luyện tư duy giải quyết vấn đề và từng bước tự xây dựng chương trình bằng Rust.

## Yêu cầu

- [Bun](https://bun.sh/) để chạy lệnh dự án đã định nghĩa trong `package.json`.
- [Rust và Cargo](https://rustup.rs/) để biên dịch và chạy chương trình Rust.

Kiểm tra cài đặt:

```sh
bun --version
rustc --version
cargo --version
```

## Cách chạy

Tại thư mục gốc, dùng Bun để chạy dự án hiện có:

```sh
bun run rust261208
```

Hoặc chạy trực tiếp bằng Cargo:

```sh
cargo run --manifest-path rust261208-hao-hoc-rust/Cargo.toml
```

Để chỉ biên dịch dự án bằng Cargo:

```sh
cargo build --manifest-path rust261208-hao-hoc-rust/Cargo.toml
```

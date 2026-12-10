# Học Rust

## Mục tiêu

Kho lưu trữ này ghi lại quá trình học và thực hành Rust qua các dự án nhỏ. Mục tiêu là nắm kiến thức nền tảng, rèn luyện tư duy giải quyết vấn đề và từng bước tự xây dựng chương trình bằng Rust.

Dự án hiện tại là **Student Manager CLI**: quản lý danh sách sinh viên và thống kê kết quả học tập ngay trong terminal.

## Yêu cầu

- [Bun](https://bun.sh/) nếu muốn chạy qua lệnh trong `package.json`.
- [Rust và Cargo](https://rustup.rs/) để biên dịch và chạy chương trình Rust.

Kiểm tra cài đặt:

```sh
bun --version
rustc --version
cargo --version
```

## Cách chạy

Tại thư mục gốc, dùng Bun để mở menu:

```sh
bun run rust261208
```

Để chạy các bài trước, dùng `bun run rust261129`, `bun run rust261201`, `bun run rust261202` hoặc `bun run rust261204`.

Hoặc chạy trực tiếp bằng Cargo:

```sh
cargo run --manifest-path rust261208-hao-hoc-rust/Cargo.toml
```

## Cách sử dụng

- Chọn `1` để thêm sinh viên, `2` để xem danh sách, `3` để tìm theo ID hoặc một phần tên.
- Chọn `4` để cập nhật thông tin theo ID, hoặc `5` để xóa theo ID và xác nhận bằng `y`.
- Chọn `6` để xem tổng số sinh viên, số lượng nam/nữ, điểm trung bình, điểm cao nhất/thấp nhất và số lượng theo học lực; chọn `0` để thoát.
- Khi nhập giới tính, dùng `1` / `Male` hoặc `2` / `Female`. Tuổi từ 1 đến 255; điểm từ 0 đến 10. Dùng dấu chấm cho điểm thập phân (ví dụ `8.5`).

Dữ liệu chỉ tồn tại trong phiên làm việc hiện tại và không được lưu sau khi thoát.

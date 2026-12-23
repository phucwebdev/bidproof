-- Thư bảo lãnh được kiểm thêm số tiền bằng chữ, ngày ký, cam kết, người ký và mức gấp 3.
-- Các mục này nằm trong cột JSON `bao_lanh` nên không đổi bảng. Ở đây chỉ điền cho gói mẫu,
-- giữ nguyên mục đã có. Gói khác để trống, máy ghi là chưa kiểm được cho đến khi có người nhập.
update goi_thau
set bao_lanh = '{"so_tien_chu": "Một trăm năm mươi triệu đồng", "ngay_ky": "2027-01-12",
    "ngay_phat_hanh": "2026-12-28", "du_cam_ket": true, "nguoi_ky_co_uy_quyen": true,
    "nop_gap_ba": false}'::jsonb || bao_lanh
where ma = 'MAU-2027-014' and bao_lanh ->> 'so_tien' = '150000000';

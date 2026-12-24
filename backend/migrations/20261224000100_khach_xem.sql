-- Vai trò chỉ xem, cho người ngoài công ty như Ban tổ chức cuộc thi.
-- `chi_xem` chặn mọi thao tác ghi ở máy chủ, kể cả đổi mật khẩu, vì tài khoản này nhiều người dùng chung.

alter table vai_tro add column chi_xem boolean not null default false;

insert into vai_tro (ma, ten, mo_ta, thu_tu, chi_xem) values
    ('khach_xem', 'Khách xem', 'Chỉ xem gói mẫu. Không sửa, không duyệt, không quản lý tài khoản.', 7, true);

insert into vai_tro_quyen (vai_tro, quyen) values
    ('khach_xem', 'xem_ca_ho_so'), ('khach_xem', 'xem_gia');

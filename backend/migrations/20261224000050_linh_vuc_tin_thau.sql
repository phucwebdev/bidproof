-- Lĩnh vực của tin thầu, do máy chủ xếp từ tiêu đề bằng quy tắc, chưa ai xác nhận.
-- Danh sách mã nằm ở backend/src/thu_thap/linh_vuc.rs; không chắc thì 'chua_ro'.
alter table tin_thau add column linh_vuc text not null default 'chua_ro';

create index tin_thau_linh_vuc on tin_thau (linh_vuc, dang_luc desc);

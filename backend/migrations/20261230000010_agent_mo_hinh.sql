-- Agent dùng mô hình ngôn ngữ: lưu từng bước gọi công cụ, thay đổi đọc được, câu hỏi cho người và lỗi.
alter table agent_lan_chay
    add column cac_buoc jsonb not null default '[]',
    add column thay_doi jsonb,
    add column cau_hoi  jsonb not null default '[]',
    add column tom_tat  text not null default '',
    add column loi      text not null default '';

alter table agent_de_xuat
    add column khoa       text not null default '',
    add column hanh_dong  text not null default '' check (hanh_dong in ('', 'dung_ban_thay', 'xin_giay_moi', 'them_nguoi')),
    add column ban_thay_id bigint references thu_vien (id) on delete set null;

-- Mỗi gói chỉ một lượt đang chạy.
create unique index agent_lan_chay_dang_chay on agent_lan_chay (goi_id) where trang_thai = 'dang_chay';

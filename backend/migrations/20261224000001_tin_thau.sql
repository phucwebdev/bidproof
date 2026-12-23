-- Tin đấu thầu thu tự động từ nguồn công khai (hiện là RSS của Báo Đấu thầu).
-- loai, tinh, gia_tri_dong, nha_thau do máy chủ tách từ tiêu đề và tóm tắt bằng quy tắc,
-- chưa ai xác nhận; không chắc thì để null (loai để 'khac').

create table tin_thau (
    id           bigint generated always as identity primary key,
    nguon        text not null,
    chuyen_muc   text not null default '',
    tieu_de      text not null,
    tom_tat      text not null default '',
    link         text not null unique,
    anh          text,
    dang_luc     timestamptz not null,
    thu_luc      timestamptz not null default now(),
    loai         text not null default 'khac'
                 check (loai in ('trung_thau', 'moi_thau', 'chi_dinh', 'dau_gia', 'khac')),
    tinh         text,
    gia_tri_dong bigint check (gia_tri_dong >= 0),
    nha_thau     text,
    -- Phiên bản bộ tách đã tạo các cột trên; đổi quy tắc thì `bidproof tach-lai` tách lại.
    phien_ban_tach smallint not null default 1
);

create index tin_thau_dang_luc on tin_thau (dang_luc desc, id desc);
create index tin_thau_loai on tin_thau (loai, dang_luc desc);
create index tin_thau_tinh on tin_thau (tinh, dang_luc desc) where tinh is not null;

-- Nhật ký mỗi lượt thu của một nguồn.
create table lan_thu (
    id       bigint generated always as identity primary key,
    nguon    text not null,
    bat_dau  timestamptz not null,
    ket_thuc timestamptz not null,
    so_doc   integer not null check (so_doc >= 0),
    so_moi   integer not null check (so_moi >= 0),
    loi      text
);

create index lan_thu_bat_dau on lan_thu (bat_dau desc);

-- Báo cho mọi máy chủ đang LISTEN (kể cả khi lệnh `bidproof thu-thap` chạy ở tiến trình khác)
-- để đẩy sự kiện SSE. Payload chỉ là id, máy chủ tự đọc lại dòng.
create function bao_tin_thau_moi() returns trigger language plpgsql as $$
begin
    perform pg_notify('tin_thau_moi', new.id::text);
    return null;
end $$;

create trigger tin_thau_moi after insert on tin_thau
    for each row execute function bao_tin_thau_moi();

create function bao_lan_thu_moi() returns trigger language plpgsql as $$
begin
    perform pg_notify('lan_thu_moi', new.id::text);
    return null;
end $$;

create trigger lan_thu_moi after insert on lan_thu
    for each row execute function bao_lan_thu_moi();

alter table tin_thau enable row level security;
alter table lan_thu enable row level security;

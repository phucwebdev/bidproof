-- Lịch sử gọi AI và bảng nháp yêu cầu chờ người duyệt. Chỉ thêm bảng mới, không sửa bảng cũ.

create table ai_lan_goi (
    id             bigint generated always as identity primary key,
    goi_id         bigint not null references goi_thau (id) on delete cascade,
    tep_id         bigint references tep (id) on delete set null,
    nguoi_dung_id  bigint references nguoi_dung (id) on delete set null,
    ten_nguoi_goi  text not null,
    nha_cung_cap   text not null check (nha_cung_cap in ('gemini', 'vnpt')),
    mo_hinh        text not null,
    muc_dich       text not null default 'trich_yeu_cau',
    trang_thai     text not null check (trang_thai in ('thanh_cong', 'loi')),
    thoi_gian_ms   integer not null default 0 check (thoi_gian_ms >= 0),
    token_vao      integer not null default 0 check (token_vao >= 0),
    token_ra       integer not null default 0 check (token_ra >= 0),
    tong_dong      integer not null default 0 check (tong_dong >= 0),
    so_khop        integer not null default 0 check (so_khop >= 0),
    loi            text not null default '',
    tao_luc        timestamptz not null default now()
);
create index ai_lan_goi_nguoi_ngay on ai_lan_goi (nguoi_dung_id, tao_luc desc);
create index ai_lan_goi_goi on ai_lan_goi (goi_id, tao_luc desc);

create table yeu_cau_nhap (
    id               bigint generated always as identity primary key,
    goi_id           bigint not null references goi_thau (id) on delete cascade,
    tep_id           bigint not null references tep (id) on delete cascade,
    lan_goi_id       bigint references ai_lan_goi (id) on delete set null,
    -- Khóa ổn định để chạy AI lần hai không tạo trùng và không ghi đè dòng người đã sửa/duyệt.
    khoa_gop         text not null,
    loai             text not null check (loai in ('bao_lanh', 'nhan_su', 'han', 'khac')),
    nhom             text not null default '',
    noi_dung         text not null check (char_length(noi_dung) between 1 and 1000),
    trang            integer not null check (trang >= 1),
    cau_goc          text not null default '',
    giay_to          text not null default '',
    phong            text not null default 'Đấu thầu',
    bat_buoc         boolean not null default true,
    tim_thay_cau_goc boolean not null default false,
    trang_thai       text not null default 'cho_duyet' check (trang_thai in ('cho_duyet', 'da_nhan', 'da_bo')),
    da_sua_tay       boolean not null default false,
    yeu_cau_ma       text,
    nguoi_duyet_id   bigint references nguoi_dung (id) on delete set null,
    ten_nguoi_duyet  text,
    duyet_luc        timestamptz,
    tao_luc          timestamptz not null default now(),
    sua_luc          timestamptz not null default now(),
    unique (goi_id, khoa_gop)
);
create index yeu_cau_nhap_goi on yeu_cau_nhap (goi_id, trang, id);

alter table ai_lan_goi enable row level security;
alter table yeu_cau_nhap enable row level security;

-- Lịch sử chạy agent và đề xuất chờ người dùng nhận. Agent chỉ được gửi đề xuất.
create table agent_lan_chay (
    id              bigint generated always as identity primary key,
    goi_id          bigint not null references goi_thau (id) on delete cascade,
    thong_bao       text not null check (char_length(thong_bao) between 1 and 20000),
    nha_cung_cap    text not null default 'mau',
    mo_hinh         text not null default 'bidproof-rule-agent',
    ngon_ngu        text not null default 'vi',
    trang_thai      text not null default 'hoan_tat' check (trang_thai in ('dang_chay', 'hoan_tat', 'loi')),
    tao_luc         timestamptz not null default now(),
    ket_thuc_luc    timestamptz
);

create table agent_de_xuat (
    id              bigint generated always as identity primary key,
    lan_chay_id     bigint not null references agent_lan_chay (id) on delete cascade,
    goi_id          bigint not null references goi_thau (id) on delete cascade,
    tieu_de         text not null check (char_length(tieu_de) between 1 and 200),
    viec_can_lam    text not null check (char_length(viec_can_lam) between 1 and 1000),
    ly_do           text not null check (char_length(ly_do) between 1 and 2000),
    cau_trich       text not null default '',
    nguoi_phu_trach text not null default '',
    trang_thai      text not null default 'cho_nhan' check (trang_thai in ('cho_nhan', 'da_nhan', 'da_bo')),
    nguoi_xu_ly_id  bigint references nguoi_dung (id) on delete set null,
    ten_nguoi_xu_ly text,
    xu_ly_luc       timestamptz,
    tao_luc         timestamptz not null default now()
);

create index agent_de_xuat_goi on agent_de_xuat (goi_id, tao_luc desc);
alter table agent_lan_chay enable row level security;
alter table agent_de_xuat enable row level security;

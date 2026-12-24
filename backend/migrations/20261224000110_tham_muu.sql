-- Tham mưu: kho gói thầu đã công khai để so đối thủ, gói tương tự, đối tác và bên mời thầu. Chỉ thêm bảng.

insert into quyen (ma, mo_ta, thu_tu) values
    ('sua_tim_hieu', 'Đánh dấu đối thủ, lưu liên hệ, lập phương án', 20);
insert into vai_tro_quyen (vai_tro, quyen) values
    ('giam_doc', 'sua_tim_hieu'), ('truong_phong', 'sua_tim_hieu'),
    ('nhan_vien', 'sua_tim_hieu'), ('lam_gia', 'sua_tim_hieu');

create table goi_cong_khai (
    id           bigint generated always as identity primary key,
    -- Mã thông báo mời thầu ở nguồn. Nạp lại cùng mã thì cập nhật, không thêm dòng.
    ma           text not null unique check (char_length(ma) between 1 and 60),
    ten          text not null,
    ben_moi_thau text not null,
    -- Tên viết thường, gộp khoảng trắng, để so tên.
    ben_khoa     text not null,
    tinh         text not null default '',
    loai_viec    text not null default '',
    hinh_thuc    text not null default '',
    gia_goi      bigint not null check (gia_goi > 0),
    gia_trung    bigint check (gia_trung > 0),
    ngay_dang    date not null,
    so_nha_thau  integer check (so_nha_thau >= 0),
    huy          boolean not null default false,
    nguon        text not null,
    -- Gói mẫu chỉ so với gói mẫu, gói thật chỉ so với gói thật.
    mau          boolean not null default false
);
create index goi_cong_khai_viec on goi_cong_khai (mau, loai_viec);
create index goi_cong_khai_ben on goi_cong_khai (ben_khoa);

-- Bên trúng, gồm từng thành viên liên danh.
create table goi_cong_khai_nha_thau (
    goi_id   bigint not null references goi_cong_khai (id) on delete cascade,
    thu_tu   integer not null,
    ten      text not null,
    ten_khoa text not null,
    primary key (goi_id, ten_khoa)
);

create table nha_thau (
    ten_khoa   text primary key,
    ten        text not null,
    tinh       text not null default '',
    chung_nhan text[] not null default '{}',
    la_minh    boolean not null default false,
    nguon      text not null default '',
    mau        boolean not null default false
);

-- Mỗi nhà thầu chỉ có một dấu trong một gói, nên không thể vừa là đối thủ vừa là đối tác.
create table danh_dau_nha_thau (
    goi_id   bigint not null references goi_thau (id) on delete cascade,
    ten_khoa text not null,
    ten      text not null,
    vai      text not null check (vai in ('doi_thu', 'doi_tac')),
    luc      timestamptz not null default now(),
    primary key (goi_id, ten_khoa)
);

-- Đầu mối cơ quan của bên mời thầu, dùng lại cho mọi gói của bên đó. Không lưu số riêng của cá nhân.
create table lien_he (
    id           bigint generated always as identity primary key,
    ben_khoa     text not null,
    ben_moi_thau text not null,
    viec         text not null check (char_length(viec) between 1 and 80),
    dau_moi      text not null check (char_length(dau_moi) between 1 and 120),
    dien_thoai   text not null default '',
    email        text not null default '',
    dia_chi      text not null default '',
    nguon        text not null check (char_length(nguon) between 1 and 300),
    ngay         date not null,
    nguoi_them_id bigint references nguoi_dung (id) on delete set null,
    check (dien_thoai <> '' or email <> '' or dia_chi <> '')
);
create index lien_he_ben on lien_he (ben_khoa);

create table phuong_an (
    goi_id       bigint not null references goi_thau (id) on delete cascade,
    ma           text not null check (ma in ('tu_lam', 'lien_danh', 'thue_ngoai')),
    doi_tac      text not null default '',
    -- Phần trăm giá trị hợp đồng đối tác nhận, chỉ dùng khi liên danh.
    ty_le        integer check (ty_le between 1 and 99),
    -- Hạng mục giao cho đối tác -> đơn giá đối tác báo, null khi liên danh hoặc chưa có báo giá.
    viec         jsonb not null default '{}',
    hieu_luc_den date,
    chon         boolean not null default false,
    primary key (goi_id, ma)
);
create unique index phuong_an_chon on phuong_an (goi_id) where chon;

alter table goi_cong_khai enable row level security;
alter table goi_cong_khai_nha_thau enable row level security;
alter table nha_thau enable row level security;
alter table danh_dau_nha_thau enable row level security;
alter table lien_he enable row level security;
alter table phuong_an enable row level security;

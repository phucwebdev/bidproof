-- Lược đồ BidProof. Máy chủ Rust kết nối thẳng Postgres bằng vai trò chủ sở hữu bảng,
-- nên bật RLS mà không tạo policy: REST API công khai của Supabase (anon, authenticated)
-- không đọc hay ghi được bảng nào.

create table goi_thau (
    id               bigint generated always as identity primary key,
    ma               text not null unique,
    ten              text not null,
    ben_moi_thau     text not null,
    ngay_dong_thau   date not null,
    bao_lanh_so_ngay integer not null check (bao_lanh_so_ngay >= 0),
    bao_lanh_so_tien bigint not null check (bao_lanh_so_tien >= 0),
    -- json chứ không phải jsonb: giữ thứ tự vai trò như hồ sơ mời thầu.
    nhan_su_can      json not null default '{}',
    -- Văn bản sửa đổi: trường vắng nghĩa là không đổi.
    sua_doi          json not null default '{}',
    bao_lanh         jsonb not null default '{}',
    -- Phần tìm hiểu gói thầu: quy mô, bên mời thầu, gói tương tự, báo giá, dự trù.
    nghien_cuu       jsonb not null,
    tao_luc          timestamptz not null default now()
);

create table yeu_cau (
    goi_id          bigint not null references goi_thau (id) on delete cascade,
    ma              text not null,
    thu_tu          integer not null,
    loai            text not null check (loai in ('bao_lanh', 'nhan_su', 'han', 'khac')),
    nhom            text not null default '',
    noi_dung        text not null,
    trang           integer not null,
    phong           text not null,
    nguoi           text not null default '',
    giay_to         text not null default '',
    truoc_dong_thau integer not null default 7,
    trang_thai      text not null default 'Chưa làm',
    primary key (goi_id, ma)
);

-- Giấy tờ và nhân sự dùng chung cho mọi gói thầu của công ty.
create table giay_to (
    id       bigint generated always as identity primary key,
    ten      text not null check (char_length(ten) between 1 and 200),
    loai     text not null default '',
    cua_ai   text not null,
    het_han  date,
    ghi_chu  text not null default '',
    da_xem   boolean not null default false,
    nhap_tay boolean not null default false,
    tao_luc  timestamptz not null default now()
);

create table nhan_su (
    id                bigint generated always as identity primary key,
    ho_ten            text not null,
    so_dinh_danh      text,
    vai_tro           text[] not null default '{}',
    chung_chi_het_han date
);

-- Trạng thái việc và điểm cần xác minh người dùng chọn trên giao diện.
create table trang_thai (
    goi_id  bigint not null references goi_thau (id) on delete cascade,
    khoa    text not null check (char_length(khoa) between 1 and 300),
    gia_tri text not null check (gia_tri in ('Chưa làm', 'Đang chờ', 'Đã gửi', 'Chưa hỏi', 'Đã hỏi', 'Đã rõ')),
    sua_luc timestamptz not null default now(),
    primary key (goi_id, khoa)
);

alter table goi_thau enable row level security;
alter table yeu_cau enable row level security;
alter table giay_to enable row level security;
alter table nhan_su enable row level security;
alter table trang_thai enable row level security;

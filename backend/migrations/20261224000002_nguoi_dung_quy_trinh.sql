-- Người dùng, vai trò, quyền và quy trình của một gói thầu.
-- Vai trò và quyền nằm trong bảng để đổi được mà không sửa mã. Máy chủ đọc bảng này ở mỗi yêu cầu.

create table vai_tro (
    ma     text primary key,
    ten    text not null unique,
    mo_ta  text not null,
    thu_tu integer not null
);

create table quyen (
    ma     text primary key,
    mo_ta  text not null,
    thu_tu integer not null
);

create table vai_tro_quyen (
    vai_tro text not null references vai_tro (ma) on delete cascade,
    quyen   text not null references quyen (ma) on delete cascade,
    primary key (vai_tro, quyen)
);

insert into vai_tro (ma, ten, mo_ta, thu_tu) values
    ('giam_doc',    'Giám đốc',              'Quyết định dự thầu hay bỏ, duyệt hồ sơ trước khi nộp.', 1),
    ('truong_phong','Trưởng phòng đấu thầu', 'Chốt bảng yêu cầu, giao việc, rà soát, ghi nhận nộp và kết quả.', 2),
    ('nhan_vien',   'Nhân viên hồ sơ',       'Nhập yêu cầu, gom và xác nhận giấy tờ, gửi rà soát chéo.', 3),
    ('lam_gia',     'Kế toán làm giá',       'Xem dự trù và báo giá, nhập thư bảo lãnh, làm việc của phòng mình.', 4),
    ('phong_ban',   'Đầu mối phòng khác',    'Chỉ thấy và làm việc được giao cho phòng mình.', 5),
    ('quan_tri',    'Quản trị tài khoản',    'Tạo, khóa tài khoản và đổi vai trò. Không xem hồ sơ thầu.', 6);

insert into quyen (ma, mo_ta, thu_tu) values
    ('xem_moi_goi',        'Xem mọi gói thầu, không cần được thêm vào gói', 1),
    ('xem_ca_ho_so',       'Xem toàn bộ hồ sơ của gói, không chỉ việc phòng mình', 2),
    ('xem_gia',            'Xem dự trù chi phí và báo giá đối tác', 3),
    ('tao_goi',            'Tạo gói thầu', 4),
    ('sua_yeu_cau',        'Thêm, xóa yêu cầu khi bảng chưa chốt', 5),
    ('chot_yeu_cau',       'Chốt hoặc mở lại bảng yêu cầu', 6),
    ('quyet_dinh_du_thau', 'Quyết định dự thầu, không dự hoặc dừng', 7),
    ('phan_cong',          'Thêm người vào gói và giao việc', 8),
    ('cap_nhat_viec',      'Đổi trạng thái mọi việc trong gói', 9),
    ('viec_phong_minh',    'Đổi trạng thái việc của phòng mình', 10),
    ('them_giay_to',       'Thêm giấy tờ vào kho', 11),
    ('xac_nhan_giay_to',   'Xác nhận đã đọc giấy tờ', 12),
    ('sua_bao_lanh',       'Nhập thông tin thư bảo lãnh', 13),
    ('gui_ra_soat',        'Gửi hồ sơ sang rà soát chéo', 14),
    ('ra_soat',            'Rà soát chéo hồ sơ do người khác gửi', 15),
    ('duyet_ho_so',        'Duyệt hồ sơ trước khi nộp', 16),
    ('ghi_nhan_nop',       'Ghi nhận đã nộp và kết quả thầu', 17),
    ('quan_ly_nguoi_dung', 'Tạo, khóa tài khoản và đổi vai trò', 18);

insert into vai_tro_quyen (vai_tro, quyen) values
    ('giam_doc', 'xem_moi_goi'), ('giam_doc', 'xem_ca_ho_so'), ('giam_doc', 'xem_gia'),
    ('giam_doc', 'quyet_dinh_du_thau'), ('giam_doc', 'duyet_ho_so'),
    ('truong_phong', 'xem_moi_goi'), ('truong_phong', 'xem_ca_ho_so'), ('truong_phong', 'xem_gia'),
    ('truong_phong', 'tao_goi'), ('truong_phong', 'sua_yeu_cau'), ('truong_phong', 'chot_yeu_cau'),
    ('truong_phong', 'phan_cong'), ('truong_phong', 'cap_nhat_viec'), ('truong_phong', 'them_giay_to'),
    ('truong_phong', 'xac_nhan_giay_to'), ('truong_phong', 'sua_bao_lanh'), ('truong_phong', 'gui_ra_soat'),
    ('truong_phong', 'ra_soat'), ('truong_phong', 'ghi_nhan_nop'),
    ('nhan_vien', 'xem_ca_ho_so'), ('nhan_vien', 'tao_goi'), ('nhan_vien', 'sua_yeu_cau'),
    ('nhan_vien', 'cap_nhat_viec'), ('nhan_vien', 'them_giay_to'), ('nhan_vien', 'xac_nhan_giay_to'),
    ('nhan_vien', 'gui_ra_soat'), ('nhan_vien', 'ra_soat'),
    ('lam_gia', 'xem_gia'), ('lam_gia', 'viec_phong_minh'), ('lam_gia', 'them_giay_to'), ('lam_gia', 'sua_bao_lanh'),
    ('phong_ban', 'viec_phong_minh'), ('phong_ban', 'them_giay_to'),
    ('quan_tri', 'quan_ly_nguoi_dung');

create table nguoi_dung (
    id             bigint generated always as identity primary key,
    email          text not null unique check (email = lower(email) and char_length(email) between 3 and 200),
    ho_ten         text not null check (char_length(ho_ten) between 1 and 100),
    phong          text not null check (phong in ('Ban giám đốc', 'Đấu thầu', 'Kế toán', 'Kỹ thuật', 'Nhân sự', 'Kinh doanh', 'Hành chính')),
    vai_tro        text not null references vai_tro (ma),
    -- Chuỗi băm argon2id. Để trống với tài khoản mẫu: không đăng nhập bằng mật khẩu được.
    mat_khau_bam   text,
    la_mau         boolean not null default false,
    khoa           boolean not null default false,
    sai_lien_tiep  integer not null default 0,
    tam_khoa_den   timestamptz,
    tao_luc        timestamptz not null default now()
);

create table phien (
    -- sha256 của mã phiên; mã gốc chỉ nằm ở trình duyệt.
    ma_bam        text primary key,
    nguoi_dung_id bigint not null references nguoi_dung (id) on delete cascade,
    het_han       timestamptz not null,
    tao_luc       timestamptz not null default now()
);
create index phien_nguoi_dung on phien (nguoi_dung_id);

alter table goi_thau
    add column linh_vuc text not null default '' check (char_length(linh_vuc) <= 60),
    add column buoc text not null default 'doc_yeu_cau' check (buoc in (
        'doc_yeu_cau', 'cho_quyet_dinh', 'chuan_bi', 'ra_soat', 'cho_duyet', 'cho_nop',
        'da_nop', 'trung_thau', 'truot', 'bo')),
    add column nguoi_tao_id bigint references nguoi_dung (id) on delete set null;
-- Gói có từ trước đã qua bước đọc yêu cầu và đang gom giấy tờ.
update goi_thau set buoc = 'chuan_bi';
update goi_thau set linh_vuc = 'Số hóa và lưu trữ' where ma = 'MAU-2027-014';

create table goi_thanh_vien (
    goi_id        bigint not null references goi_thau (id) on delete cascade,
    nguoi_dung_id bigint not null references nguoi_dung (id) on delete cascade,
    them_luc      timestamptz not null default now(),
    primary key (goi_id, nguoi_dung_id)
);
create index goi_thanh_vien_nguoi on goi_thanh_vien (nguoi_dung_id);

-- Người nhận việc. Cột nguoi (chữ) giữ lại để hiện tên khi người đó chưa có tài khoản.
alter table yeu_cau add column nguoi_dung_id bigint references nguoi_dung (id) on delete set null;
create index yeu_cau_nguoi_dung on yeu_cau (nguoi_dung_id) where nguoi_dung_id is not null;
alter table giay_to add column nguoi_them_id bigint references nguoi_dung (id) on delete set null;

-- Nhật ký chỉ thêm. ten_nguoi chép lại lúc ghi để tài khoản bị xóa vẫn biết ai làm.
create table nhat_ky (
    id            bigint generated always as identity primary key,
    goi_id        bigint references goi_thau (id) on delete cascade,
    nguoi_dung_id bigint references nguoi_dung (id) on delete set null,
    ten_nguoi     text not null,
    viec          text not null,
    tu_buoc       text,
    den_buoc      text,
    ghi_chu       text not null default '' check (char_length(ghi_chu) <= 1000),
    luc           timestamptz not null default now()
);
create index nhat_ky_goi on nhat_ky (goi_id, id desc);

alter table vai_tro enable row level security;
alter table quyen enable row level security;
alter table vai_tro_quyen enable row level security;
alter table nguoi_dung enable row level security;
alter table phien enable row level security;
alter table goi_thanh_vien enable row level security;
alter table nhat_ky enable row level security;

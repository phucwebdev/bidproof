-- Nộp giấy tờ theo từng yêu cầu, soi từng tệp, nghi vấn và duyệt. Chỉ thêm bảng và cột.

insert into quyen (ma, mo_ta, thu_tu) values
    ('duyet_giay_to', 'Duyệt giấy tờ người khác nộp', 19);
-- Giám đốc cũng duyệt được, để giấy tờ do chính trưởng phòng nộp vẫn có người duyệt.
insert into vai_tro_quyen (vai_tro, quyen) values
    ('truong_phong', 'duyet_giay_to'), ('giam_doc', 'duyet_giay_to');

-- Chủ dự án được giao việc và duyệt giấy tờ, chỉ trong gói này.
alter table goi_thanh_vien add column chu_du_an boolean not null default false;

-- Để trống thì hạn nộp tính lùi từ ngày đóng thầu theo truoc_dong_thau.
alter table yeu_cau add column han_nop date;

create table tep (
    id           bigint generated always as identity primary key,
    goi_id       bigint not null references goi_thau (id) on delete cascade,
    -- Để trống là hồ sơ mời thầu của gói.
    yeu_cau_ma   text,
    lan_nop      integer not null check (lan_nop > 0),
    ten          text not null check (char_length(ten) between 1 and 200),
    loai         text not null check (loai in ('pdf', 'docx')),
    kich_thuoc   bigint not null check (kich_thuoc > 0),
    ma_bam       text not null,
    noi_dung     bytea not null,
    trang_thai   text not null default 'cho_doc' check (trang_thai in ('cho_doc', 'dang_doc', 'da_doc', 'loi')),
    doc_luc      timestamptz,
    so_lan_doc   integer not null default 0,
    -- DOCX không có số trang cố định nên để trống.
    so_trang     integer,
    -- Số liệu đọc từ tệp, và người nộp đã kiểm lại chưa.
    so_lieu      jsonb not null default '{}',
    da_kiem_so   boolean not null default false,
    nguoi_nop_id bigint references nguoi_dung (id) on delete set null,
    ten_nguoi_nop text not null,
    nop_luc      timestamptz not null default now(),
    duyet_boi_id bigint references nguoi_dung (id) on delete set null,
    ten_nguoi_duyet text,
    duyet_luc    timestamptz,
    -- Không xóa được yêu cầu đã có tệp.
    foreign key (goi_id, yeu_cau_ma) references yeu_cau (goi_id, ma)
);
create unique index tep_lan_nop on tep (goi_id, coalesce(yeu_cau_ma, ''), lan_nop);
create index tep_cho_doc on tep (id) where trang_thai in ('cho_doc', 'dang_doc');

create table tep_trang (
    tep_id   bigint not null references tep (id) on delete cascade,
    trang    integer not null,
    chu      text not null,
    cach_doc text not null default 'co_san' check (cach_doc in ('co_san', 'chua_doc_duoc')),
    primary key (tep_id, trang)
);

create table nghi_van (
    id          bigint generated always as identity primary key,
    tep_id      bigint not null references tep (id) on delete cascade,
    -- Mã tình huống đã thử, mỗi tệp một dòng cho mỗi mã.
    ma          text not null,
    muc         text not null check (muc in ('do', 'vang', 'xam', 'dat')),
    can_cu      text check (can_cu in ('da_xay_ra', 'suy_tu_cau_chu', 'thu_cho_chac')),
    tieu_de     text not null,
    noi_dung    text not null,
    trang       integer,
    doan        text not null default '',
    tra_loi     text not null default '' check (char_length(tra_loi) <= 1000),
    nguoi_tra_loi text,
    tra_loi_luc timestamptz,
    thu_tu      integer not null default 0,
    unique (tep_id, ma)
);

-- Giấy tờ trong kho lấy từ tệp đã duyệt.
alter table giay_to add column tep_id bigint references tep (id) on delete set null;

alter table tep enable row level security;
alter table tep_trang enable row level security;
alter table nghi_van enable row level security;

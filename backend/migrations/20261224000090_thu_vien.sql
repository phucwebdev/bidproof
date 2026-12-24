-- Thư viện đề phòng: bản thay thế cất sẵn cho từng loại giấy tờ. Chỉ thêm bảng và cột.

create table thu_vien (
    id           bigint generated always as identity primary key,
    -- ban_that: giấy thật còn hạn. ban_soan: văn bản công ty tự viết. can_xin: phải đi xin nơi cấp.
    loai         text not null check (loai in ('ban_that', 'ban_soan', 'can_xin')),
    -- Tên giấy tờ mà bản này thay được, như cột giay_to của yeu_cau.
    giay_to      text not null check (char_length(giay_to) between 1 and 200),
    -- Để trống là dùng được cho mọi gói.
    goi_id       bigint references goi_thau (id) on delete cascade,
    dung_khi     text not null default '' check (char_length(dung_khi) <= 500),
    het_han      date,
    -- Ai lo việc này và phải xong khi nào, dùng cho giấy cần xin.
    nguoi_dung_id bigint references nguoi_dung (id) on delete set null,
    han          date,
    phong        text not null,
    nguoi_them_id bigint references nguoi_dung (id) on delete set null,
    ten_nguoi_them text not null,
    them_luc     timestamptz not null default now(),
    ten_tep      text check (char_length(ten_tep) between 1 and 200),
    loai_tep     text check (loai_tep in ('pdf', 'docx')),
    ma_bam       text,
    noi_dung     bytea,
    duyet_boi_id bigint references nguoi_dung (id) on delete set null,
    ten_nguoi_duyet text,
    duyet_luc    timestamptz,
    -- Người duyệt trả lại thì ghi cần sửa gì. Tải bản khác lên thì xóa.
    tra_lai      text not null default '' check (char_length(tra_lai) <= 1000),
    check ((noi_dung is null) = (ten_tep is null) and (noi_dung is null) = (loai_tep is null)
        and (noi_dung is null) = (ma_bam is null)),
    check (loai <> 'can_xin' or noi_dung is null),
    check (duyet_luc is null or noi_dung is not null)
);
create index thu_vien_goi on thu_vien (goi_id);

-- Lần nộp này lấy từ thư viện.
alter table tep add column thu_vien_id bigint references thu_vien (id) on delete set null;

alter table thu_vien enable row level security;

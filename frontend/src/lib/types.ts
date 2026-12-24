// Kiểu dữ liệu trả về từ /api/du-lieu của backend Rust (backend/src/web.rs, du_lieu_frontend). Giữ đúng tên trường hai bên.

export type KetLuan = "Đạt" | "Thiếu" | "Cần người xem" | "Chưa kiểm được"
export const KET_LUAN: KetLuan[] = ["Thiếu", "Cần người xem", "Chưa kiểm được", "Đạt"]

export interface YeuCau {
  ma: string
  loai: string
  nhom: string
  noi_dung: string
  trang: number
  phong: string
  nguoi: string
  /** Tài khoản nhận việc, null khi chưa giao cho ai có tài khoản. */
  nguoi_dung_id: number | null
  giay_to: string
  truoc_dong_thau: number
  trang_thai: string
}

export interface KetQua {
  muc: string
  ket_luan: KetLuan
  ly_do: string
  trong_ho_so: string
  phai_la: string
}

export interface DongYeuCau {
  yc: YeuCau
  kq: KetQua
  han: string
  doi: boolean
}

export interface GoiThau {
  ten: string
  ma: string
  ben_moi_thau: string
  ngay_dong_thau: string
  bao_lanh_so_ngay: number
  bao_lanh_so_tien: number
  nhan_su_can: Record<string, number>
  yeu_cau: YeuCau[]
}

export interface GiayTo {
  /** null khi backend chạy bằng dữ liệu trong bộ nhớ. */
  id: number | null
  nguoi_them_id: number | null
  ten: string
  loai: string
  cua_ai: string
  het_han: string | null
  ghi_chu: string
  da_xem: boolean
}

export interface NhanSu {
  ho_ten: string
  so_dinh_danh: string | null
  vai_tro: string[]
  chung_chi_het_han: string | null
}

export interface GoiTuongTu {
  ten: string
  ben_moi_thau: string
  nam: number
  gia_goi: number
  gia_trung: number
  so_trang: number | null
  so_ngay: number
  so_nha_thau: number
  trung_thau: string
  nguon: string
  don_gia: number | null
  trang_moi_ngay: number | null
  giam_gia: number
}

export interface BaoGia {
  hang_muc: string
  doi_tac: string
  don_gia: number
  gom_thue: boolean | null
  thue_suat: number | null
  hieu_luc_den: string | null
  giao_ngay: number
  bao_hanh_thang: number
  gia_gom_thue: number | null
}

export interface NghiVan {
  ma: string
  quan_trong: boolean
  van_de: string
  can_cu: string
  hoi_ai: string
  cau_hoi: string
  trang: string
}

export interface DuLieu {
  sua_doi: boolean
  goi: GoiThau
  ngay_dong_thau_goc: string
  van_ban_sua_doi: SuaDoi
  giay_to: GiayTo[]
  bao_lanh: {
    ben_thu_huong: string | null
    so_tien: number | null
    ngay_hieu_luc: string | null
    ngay_het_han: string | null
    so_tien_chu: string | null
    ngay_ky: string | null
    ngay_phat_hanh: string | null
    du_cam_ket: boolean | null
    nguoi_ky_co_uy_quyen: boolean | null
    nop_gap_ba: boolean | null
  }
  bang: DongYeuCau[]
  dem: Record<KetLuan, number>
  ra_soat: KetQua[]
  xep: {
    ket_luan: KetLuan
    tong_thieu: number
    dong: { vai_tro: string; can: number; co: number; thieu: number }[]
    nguoi: { nguoi: NhanSu; xep_vao: string | null; tinh_trang: string }[]
  }
  nc: {
    quy_mo: { gia_goi: number; so_trang: number; so_ngay: number }
    ben_moi_thau: {
      ten: string
      loai: string
      dia_ban: string
      nguoi_lien_he: string
      nguon_von: string
      tam_ung: string | null
      ngay_thanh_toan: number | null
    }
    goi_tuong_tu: GoiTuongTu[]
    du_phong_phan_tram: number
    cau_hoi_chung: { cau_hoi: string; vi_sao: string; hoi_ai: string }[]
  }
  ck: {
    ngay_tra: string
    goi_tuong_tu: {
      goi: string
      gia_goi_ty: number
      gia_nha_thau_ty: number
      loai_gia: string
      so_nha_thau: number
      nha_thau: string
      nguon: string
      giam_gia: number
    }[]
    don_gia_trang: { nguon_so_lieu: string; tong_dong: number; so_trang: number; nguon: string; dong_moi_trang: number }[]
    may_quet: { may: string; nha_ban: string; gia_dong: number; vat: string; cong_suat_to_ngay: number | null; nguon: string }[]
  }
  bao_gia: Record<string, { bao_gia: BaoGia; vuong: string[]; chon: boolean }[]>
  du_tru: {
    hang_muc: { ten: string; don_vi: string; khoi_luong: number; don_gia: number | null; bao_gia: string | null }
    don_gia: number | null
    nguon: string
  }[]
  tong: number | null
  giua: number | null
  cua_ben: GoiTuongTu[]
  nha_thau_ben: { ten: string; so_goi: number; tien: number }[]
  nghi_van: NghiVan[]
  /** Trạng thái người dùng đã lưu, theo khóa. */
  trang_thai: Record<string, string>
}

/** Soi cả gói (backend/src/quy_tac/thu_doi.rs). */
export type MauDiem = "do" | "vang" | "xam"

export interface Diem {
  khoa: string
  /** Rỗng với điểm rút từ phần tìm hiểu. */
  ma_yc: string
  loai: string
  ten: string
  trang: number
  phong: string
  nguoi: string
  ket_luan: KetLuan
  ly_do: string
  mau: MauDiem
  /** Ngày đóng thầu lùi thêm được ngần này ngày mà vẫn đạt. */
  chiu_them: number | null
  hong_khi: string[]
  phuong_an: string | null
  hoi_ai: string | null
  cau_hoi: string | null
  trang_tim_hieu: string | null
}

export interface DongDoi {
  khoa: string
  ma_yc: string
  ten: string
  phong: string
  nguoi: string
  truoc: KetLuan
  ly_do_truoc: string
  sau: KetLuan
  ly_do_sau: string
  xau_di: boolean
}

export interface SuaDoi {
  ngay_dong_thau: string | null
  bao_lanh_so_ngay: number | null
  bao_lanh_so_tien: number | null
  nhan_su_can: Record<string, number> | null
}

export interface KichBan {
  ma: string
  ten: string
  can_cu: "da_xay_ra" | "thu_cho_chac"
  sua_doi: SuaDoi
  doi: DongDoi[]
}

export interface KetQuaSoi {
  ngay_dong_thau: string
  han_hoi: string
  diem: Diem[]
  kich_ban: KichBan[]
  chuan_bi: { khoa: string; ten: string; phong: string; giup: string[] }[]
  yen_sau_chuan_bi: number
}

// Nộp, soi và duyệt từng đầu giấy tờ (backend/src/nop.rs).

export type TrangThaiNop = "chua_nop" | "dang_doc" | "con_nghi_van" | "cho_duyet" | "da_duyet"

export interface NghiVanTep {
  id: number
  ma: string
  muc: MauDiem | "dat"
  can_cu: "da_xay_ra" | "suy_tu_cau_chu" | "thu_cho_chac" | null
  tieu_de: string
  noi_dung: string
  trang: number | null
  /** Đoạn chữ trong tệp, rỗng khi không có. */
  doan: string
  tra_loi: string
  nguoi_tra_loi: string | null
  can_tra_loi: boolean
}

export interface GiayToNop {
  ma: string
  loai: string
  noi_dung: string
  trang: number
  giay_to: string
  phong: string
  nguoi: string
  nguoi_dung_id: number | null
  han: string
  trang_thai: TrangThaiNop
  cua_toi: boolean
  duyet_duoc: boolean
  tep: {
    id: number
    lan_nop: number
    ten: string
    trang_thai: string
    so_trang: number | null
    da_kiem_so: boolean
    ten_nguoi_nop: string
    nop_luc: string
    ten_nguoi_duyet: string | null
    duyet_luc: string | null
  } | null
  /** Chỉ có ở thư bảo lãnh và giấy có hạn. */
  so_lieu: {
    het_han: string | null
    khong_thoi_han: boolean
    bao_lanh: DuLieu["bao_lanh"] | null
    nguon: Record<string, { doan: string; trang: number }>
  } | null
  nghi_van: NghiVanTep[]
  lan_truoc: { id: number; lan_nop: number; ten: string; ten_nguoi_nop: string; nop_luc: string }[]
  /** Bản trong thư viện đề phòng thay được cho giấy tờ này. */
  du_phong: (Pick<BanDuPhong, "id" | "loai" | "trang_thai" | "dung_khi" | "ten_tep" | "het_han" | "nguoi" | "han"> & { dung_duoc: boolean })[]
}

// Thư viện đề phòng (backend/src/thu_vien.rs).

export type LoaiBan = "ban_that" | "ban_soan" | "can_xin"
export type TrangThaiBan = "san_sang" | "cho_duyet" | "bi_tra_lai" | "can_xin" | "chua_co_tep" | "het_han"

export interface BanDuPhong {
  id: number
  loai: LoaiBan
  giay_to: string
  /** null khi dùng được cho mọi gói. */
  goi: string | null
  dung_khi: string
  het_han: string | null
  nguoi: string
  han: string | null
  phong: string
  ten_nguoi_them: string
  ten_tep: string | null
  ma_bam: string | null
  ten_nguoi_duyet: string | null
  /** Lý do trả lại, rỗng khi không bị trả. */
  tra_lai: string
  trang_thai: TrangThaiBan
  sap_het_han: boolean
  cua_toi: boolean
  duyet_duoc: boolean
}

export interface ThuVien {
  quyen: { them: boolean; giao: boolean }
  ban: BanDuPhong[]
}

export interface BangNop {
  quyen: { giao: boolean; duyet: boolean; tai_ho_so_moi_thau: boolean }
  giay_to: GiayToNop[]
}

export interface HoiDap {
  cau_hoi: string
  noi_dung: string
  trang: number[]
}

// Người dùng, quyền và quy trình (backend/src/nguoi_dung.rs, backend/src/quy_trinh.rs).

export type Quyen =
  | "xem_moi_goi"
  | "sua_tim_hieu"
  | "xem_ca_ho_so"
  | "xem_gia"
  | "tao_goi"
  | "sua_yeu_cau"
  | "chot_yeu_cau"
  | "quyet_dinh_du_thau"
  | "phan_cong"
  | "cap_nhat_viec"
  | "viec_phong_minh"
  | "them_giay_to"
  | "xac_nhan_giay_to"
  | "sua_bao_lanh"
  | "gui_ra_soat"
  | "ra_soat"
  | "duyet_ho_so"
  | "ghi_nhan_nop"
  | "duyet_giay_to"
  | "quan_ly_nguoi_dung"

export interface Toi {
  id: number
  ten_dang_nhap: string
  ho_ten: string
  phong: string
  vai_tro: string
  ten_vai_tro: string
  quyen: Quyen[]
  /** Khách chỉ xem: backend chặn mọi thao tác ghi. */
  chi_xem: boolean
}

export interface NguoiDung extends Omit<Toi, "quyen" | "chi_xem"> {
  khoa: boolean
  /** Chưa có mật khẩu thì chưa đăng nhập được. */
  co_mat_khau: boolean
}

export interface BangVaiTro {
  vai_tro: { ma: string; ten: string; mo_ta: string; quyen: Quyen[] }[]
  quyen: { ma: Quyen; mo_ta: string }[]
  phong: string[]
  linh_vuc: string[]
}

export type MaBuoc =
  | "doc_yeu_cau"
  | "cho_quyet_dinh"
  | "chuan_bi"
  | "ra_soat"
  | "cho_duyet"
  | "cho_nop"
  | "da_nop"
  | "trung_thau"
  | "truot"
  | "bo"

export interface GoiTomTat {
  ma: string
  ten: string
  ben_moi_thau: string
  linh_vuc: string
  buoc: MaBuoc
  ngay_dong_thau: string
}

export interface ChuyenBuoc {
  den: MaBuoc
  ten: string
  /** Có thì phải ghi, đây là câu hỏi cho ô ghi chú. */
  ghi_chu: string | null
  duoc: boolean
  vi_sao: string | null
}

export interface QuyTrinh {
  ma: string
  buoc: MaBuoc
  ten_buoc: string
  cac_buoc: { ma: MaBuoc; ten: string; mo_ta: string }[]
  ket_thuc: { ma: MaBuoc; ten: string }[]
  tong_yeu_cau: number
  chua_dat: number
  chuyen: ChuyenBuoc[]
  nhat_ky: { id: number; ten_nguoi: string; viec: string; tu_buoc: string | null; den_buoc: string | null; ghi_chu: string; luc: string }[]
  thanh_vien: { id: number; ho_ten: string; phong: string; vai_tro: string; ten_vai_tro: string }[]
}

/** Tên ngắn của bước, dùng ở danh sách gói. */
export const TEN_BUOC: Record<MaBuoc, string> = {
  doc_yeu_cau: "Đọc hồ sơ mời thầu",
  cho_quyet_dinh: "Quyết định dự thầu",
  chuan_bi: "Chuẩn bị hồ sơ",
  ra_soat: "Rà soát chéo",
  cho_duyet: "Giám đốc duyệt",
  cho_nop: "Ký số và nộp",
  da_nop: "Chờ kết quả",
  trung_thau: "Trúng thầu",
  truot: "Không trúng",
  bo: "Không dự thầu",
}

// Tham mưu (backend/src/quy_tac/tham_muu.rs).

export interface GoiCongKhai {
  ma: string
  ten: string
  ben_moi_thau: string
  tinh: string
  loai_viec: string
  hinh_thuc: string
  gia_goi: number
  gia_trung: number | null
  ngay_dang: string
  so_nha_thau: number | null
  huy: boolean
  nguon: string
  nha_thau: string[]
}

export type VaiNhaThau = "doi_thu" | "doi_tac"

export interface NhaThau {
  ten: string
  la_minh: boolean
  danh_dau: VaiNhaThau | null
  tinh: string
  chung_nhan: string[]
  so_goi: number
  cung_viec: number
  cung_ben: number
  cung_tinh: number
  lon_nhat: number | null
  giam_giua: number | null
  gan_nhat: string | null
  tung_lien_danh: boolean
  goi: GoiCongKhai[]
}

export type GoiSoSanh = GoiCongKhai & { giam: number; bo: boolean }

export interface UngVien extends NhaThau {
  /** Mã yêu cầu -> căn cứ cho thấy bên này bù được. */
  bu: Record<string, string>
  hoi: string[]
}

export type MaPhuongAn = "tu_lam" | "lien_danh" | "thue_ngoai"

export interface PhuongAn {
  ma: MaPhuongAn
  ten: string
  doi_tac: string
  ty_le: number | null
  viec: Record<string, number | null>
  hieu_luc_den: string | null
  chon: boolean
  /** null khi còn vướng. */
  chi_phi: number | null
  /** Cùng thứ tự với `muc_gia`. */
  con_lai: (number | null)[]
  vuong: string[]
}

export interface LienHe {
  id: number
  viec: string
  dau_moi: string
  dien_thoai: string
  email: string
  dia_chi: string
  nguon: string
  ngay: string
}

export interface ThamMuu {
  /** Được đánh dấu, lưu liên hệ. */
  sua: boolean
  hinh_thuc: string[]
  goi: { ben_moi_thau: string; tinh: string; loai_viec: string; hinh_thuc: string; gia_goi: number }
  den_ngay: string | null
  /** null khi không được xem. */
  doi_thu: { minh: NhaThau | null; ds: NhaThau[]; tong: number } | null
  tuong_tu: {
    ds: GoiSoSanh[]
    noi_rong: string[]
    so_tinh: number
    giua: number | null
    p10: number | null
    p90: number | null
    theo_so_nha_thau: { ten: string; so_goi: number; giua: number | null }[]
  }
  /** null khi không được xem giá. */
  doi_tac: {
    thieu: { ma: string; noi_dung: string; ket_luan: KetLuan; cach: string }[]
    ung_vien: UngVien[]
    muc_gia: { ten: string; giam: number; gia: number }[]
    phuong_an: PhuongAn[]
  } | null
  ben: {
    ten: string
    tinh: string
    so_goi: number
    tong_trung: number
    giam_giua: number | null
    so_huy: number
    nha_thau: { ten: string; so_goi: number; tien: number }[]
    van_de: { ma: string; van_de: string; can_cu: string; cau_hoi: string }[]
    goi: GoiCongKhai[]
  }
  lien_he: LienHe[]
  tin: { tieu_de: string; link: string; dang_luc: string }[]
}

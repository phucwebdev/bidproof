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
  van_ban_sua_doi: { ngay_dong_thau: string | null; bao_lanh_so_ngay: number | null; bao_lanh_so_tien: number | null; nhan_su_can: Record<string, number> | null }
  giay_to: GiayTo[]
  bao_lanh: { ben_thu_huong: string | null; so_tien: number | null; ngay_hieu_luc: string | null; ngay_het_han: string | null }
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

export interface HoiDap {
  cau_hoi: string
  noi_dung: string
  trang: number[]
}

// Kiểu và cách hiển thị tin thầu (dùng được ở cả server và client). Không tính nghiệp vụ ở đây.
import { so, ty } from "@/lib/format"

export const LOAI_TIN = ["trung_thau", "moi_thau", "chi_dinh", "dau_gia", "khac"] as const
export type LoaiTin = (typeof LOAI_TIN)[number]

export const TEN_LOAI: Record<LoaiTin, string> = {
  trung_thau: "Trúng thầu",
  moi_thau: "Mời thầu",
  chi_dinh: "Chỉ định thầu",
  dau_gia: "Đấu giá",
  khac: "Khác",
}

/** Chấm màu theo loại, chỉ lấy từ token biểu đồ. Chữ luôn đi kèm nên màu không phải tín hiệu duy nhất. */
export const MAU_LOAI: Record<LoaiTin, string> = {
  trung_thau: "bg-chart-4",
  moi_thau: "bg-chart-1",
  chi_dinh: "bg-chart-5",
  dau_gia: "bg-chart-2",
  khac: "bg-muted-foreground/50",
}

/** Mã lĩnh vực do backend xếp (backend/src/thu_thap/linh_vuc.rs). Tên dùng chung với lĩnh vực của gói thầu. */
export const TEN_LINH_VUC = {
  so_hoa: "Số hóa và lưu trữ",
  cntt: "Công nghệ thông tin",
  giao_thong: "Giao thông",
  truong_hoc: "Giáo dục",
  y_te: "Y tế",
  dien: "Điện và năng lượng",
  nuoc_moi_truong: "Thủy lợi và môi trường",
  ha_tang_do_thi: "Hạ tầng đô thị",
  xay_dung: "Xây dựng khác",
  hang_hoa: "Hàng hóa khác",
  tu_van: "Tư vấn và dịch vụ",
  dau_gia_dat: "Đấu giá đất, nhà",
  dau_gia_khac: "Đấu giá tài sản khác",
  chua_ro: "Chưa rõ lĩnh vực",
} as const
export type LinhVuc = keyof typeof TEN_LINH_VUC

/** Thứ tự và tiêu đề nhóm trong dropdown lĩnh vực. */
export const NHOM_LINH_VUC: { ten: string; ma: LinhVuc[] }[] = [
  {
    ten: "Gói thầu",
    ma: ["so_hoa", "cntt", "giao_thong", "truong_hoc", "y_te", "dien", "nuoc_moi_truong", "ha_tang_do_thi", "xay_dung", "hang_hoa", "tu_van"],
  },
  { ten: "Đấu giá tài sản", ma: ["dau_gia_dat", "dau_gia_khac"] },
  { ten: "Khác", ma: ["chua_ro"] },
]

export const laLinhVuc = (v: string | undefined | null): v is LinhVuc => !!v && Object.hasOwn(TEN_LINH_VUC, v)

export interface Tin {
  id: number
  nguon: string
  chuyen_muc: string
  tieu_de: string
  tom_tat: string
  link: string
  anh: string | null
  dang_luc: string
  thu_luc: string
  loai: LoaiTin
  linh_vuc: LinhVuc
  tinh: string | null
  gia_tri_dong: number | null
  nha_thau: string | null
  tach_tu_dong: boolean
}

export interface DanhSachTin {
  tong: number
  trang: number
  so: number
  muc: Tin[]
  co_csdl: boolean
}

export interface LanThu {
  nguon: string
  bat_dau: string
  ket_thuc: string | null
  so_doc: number
  so_moi: number
  loi: string | null
}

export interface ThongKeTin {
  tong: number
  hom_nay: number
  theo_linh_vuc: { linh_vuc: LinhVuc; so: number }[]
  theo_loai: { loai: LoaiTin; so: number }[]
  theo_tinh: { tinh: string | null; so: number; tong_gia_tri: number }[]
  theo_ngay: { ngay: string; so: number }[]
  lan_thu_cuoi: LanThu | null
  dang_thu: boolean
  chu_ky_giay: number
  co_csdl: boolean
  tu_thu: boolean
}

export interface BoLocTin {
  q: string
  loai: LoaiTin | ""
  linhVuc: LinhVuc | ""
  tinh: string
}

export const SO_MOI_TRANG = 30

export function chuoiTruyVan(loc: BoLocTin, trang = 1, soMuc = SO_MOI_TRANG) {
  const p = new URLSearchParams()
  if (loc.q.trim()) p.set("q", loc.q.trim())
  if (loc.loai) p.set("loai", loc.loai)
  if (loc.linhVuc) p.set("linh_vuc", loc.linhVuc)
  if (loc.tinh) p.set("tinh", loc.tinh)
  p.set("trang", String(trang))
  p.set("so", String(soMuc))
  return p.toString()
}

export const laLoai = (v: string | undefined | null): v is LoaiTin => !!v && (LOAI_TIN as readonly string[]).includes(v)

const VN = "Asia/Ho_Chi_Minh"
const fGio = new Intl.DateTimeFormat("vi-VN", { timeZone: VN, hour: "2-digit", minute: "2-digit", hour12: false })
const fNgay = new Intl.DateTimeFormat("vi-VN", { timeZone: VN, day: "2-digit", month: "2-digit" })
const fDay = new Intl.DateTimeFormat("vi-VN", { timeZone: VN, day: "2-digit", month: "2-digit", year: "numeric", hour: "2-digit", minute: "2-digit", hour12: false })
const fKhoa = new Intl.DateTimeFormat("en-CA", { timeZone: VN, year: "numeric", month: "2-digit", day: "2-digit" })

/** Giờ:phút theo giờ Việt Nam. */
export const gioVN = (iso: string) => fGio.format(new Date(iso))
/** Ngày/tháng theo giờ Việt Nam. */
export const ngayThangVN = (iso: string) => fNgay.format(new Date(iso))
/** Đầy đủ ngày giờ, dùng cho title. */
export const ngayGioVN = (iso: string) => fDay.format(new Date(iso))
/** YYYY-MM-DD theo giờ Việt Nam. */
export const khoaNgayVN = (d: Date) => fKhoa.format(d)

/** Nhãn ngắn dưới giờ đăng: "vừa xong", "12 phút trước", "hôm nay", "hôm qua", hoặc ngày/tháng. */
export function nhanNgay(iso: string, bayGio: number) {
  const d = new Date(iso)
  const phut = Math.floor((bayGio - d.getTime()) / 60000)
  if (phut < 1) return "vừa xong"
  if (phut < 60) return `${phut} phút trước`
  const hom = khoaNgayVN(new Date(bayGio))
  const ngayTin = khoaNgayVN(d)
  if (ngayTin === hom) return "hôm nay"
  if (ngayTin === khoaNgayVN(new Date(bayGio - 86_400_000))) return "hôm qua"
  return ngayThangVN(iso)
}

/** "26,55 tỷ đồng"; dưới một tỷ thì đổi ra triệu. */
export const giaTri = (dong: number) => (dong >= 1e9 ? `${ty(dong)} đồng` : `${so(dong / 1e6)} triệu đồng`)

/** "5 phút", "1 giờ", "90 giây". */
export function chuKy(giay: number) {
  if (giay % 3600 === 0) return `${giay / 3600} giờ`
  if (giay % 60 === 0) return `${giay / 60} phút`
  return `${giay} giây`
}

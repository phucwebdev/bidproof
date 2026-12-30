import "server-only"

import { cookies } from "next/headers"
import { redirect } from "next/navigation"

import { API } from "@/lib/may-chu"

import type { DanhSachTin, ThongKeTin } from "@/lib/tin-thau"
import type { BangNop, BangVaiTro, ThuVien, DuLieu, GiayTo, DongDoi, GoiTomTat, HoiDap, KetQuaSoi, NguoiDung, QuyTrinh, SuaDoi, ThamMuu, Toi } from "@/lib/types"

// Backend Rust là nơi tính ngày, tiền và xếp người. Next.js chỉ hiển thị.

/** Tên cookie giữ mã phiên. Cookie httpOnly nên mã không lộ cho JavaScript ở trình duyệt. */
export const COOKIE_PHIEN = "phien"
/** Mã gói thầu đang mở. */
export const COOKIE_GOI = "goi"

export async function dauPhien(): Promise<Record<string, string>> {
  const ma = (await cookies()).get(COOKIE_PHIEN)?.value
  return ma ? { authorization: `Bearer ${ma}` } : {}
}

export class LoiApi extends Error {
  constructor(
    readonly ma: number,
    duong: string,
  ) {
    super(`API ${duong} trả về ${ma}`)
  }
}

/** Hết phiên thì về trang đăng nhập. */
async function lay<T>(duong: string): Promise<T> {
  const r = await fetch(`${API}${duong}`, { cache: "no-store", headers: await dauPhien() })
  if (r.status === 401) redirect("/dang-nhap")
  if (!r.ok) throw new LoiApi(r.status, duong)
  return r.json() as Promise<T>
}

/** Trả `khac` khi backend báo đúng một trong các mã lỗi này; lỗi khác vẫn ném ra. */
async function layHoac<T, K>(duong: string, ma: number | number[], khac: K): Promise<T | K> {
  try {
    return await lay<T>(duong)
  } catch (e) {
    if (e instanceof LoiApi && [ma].flat().includes(e.ma)) return khac
    throw e
  }
}

const thamSo = (suaDoi: boolean, goi?: string) => {
  const q = new URLSearchParams()
  if (suaDoi) q.set("sua_doi", "true")
  if (goi) q.set("goi", goi)
  return q.size ? `?${q}` : ""
}

/** null khi người này chưa có gói nào. Gói trong cookie không còn xem được thì lấy gói đầu tiên. */
export async function layDuLieu(suaDoi: boolean, goi?: string): Promise<DuLieu | null> {
  const d = await layHoac<DuLieu, null>(`/api/du-lieu${thamSo(suaDoi, goi)}`, 404, null)
  return d ?? (goi ? layDuLieu(suaDoi) : null)
}
/** Gói mẫu cho trang giới thiệu, không cần đăng nhập. */
export const layDuLieuMau = (suaDoi: boolean) => lay<DuLieu>(`/api/du-lieu-mau${thamSo(suaDoi)}`)

/** Rỗng với người chỉ xem được việc của phòng mình. */
export async function layHoiDap(): Promise<HoiDap[]> {
  const goi = (await cookies()).get(COOKIE_GOI)?.value
  const ds = (g?: string) => layHoac<HoiDap[], []>(`/api/hoi-dap${thamSo(false, g)}`, 403, [])
  try {
    return await ds(goi)
  } catch (e) {
    if (goi && e instanceof LoiApi && e.ma === 404) return ds()
    throw e
  }
}

export const layToi = () => lay<Toi>("/api/toi")
export interface AgentDeXuat {
  id: number
  lan_chay_id: number
  tieu_de: string
  viec_can_lam: string
  ly_do: string
  cau_trich: string
  nguoi_phu_trach: string
  hanh_dong: "" | "dung_ban_thay" | "xin_giay_moi" | "them_nguoi"
  trang_thai: "cho_nhan" | "da_nhan" | "da_bo"
  ten_nguoi_xu_ly: string | null
  xu_ly_luc: string | null
}
export interface AgentBuoc {
  luot: number
  cong_cu: string
  /** false là lớp chặn từ chối. */
  duoc: boolean
  ket_qua: { refused?: string }
  sau_ms: number
}
export interface AgentLanChay {
  id: number
  goi_id: number
  thong_bao: string
  nha_cung_cap: string
  mo_hinh: string
  ngon_ngu: string
  trang_thai: "dang_chay" | "hoan_tat" | "loi"
  tao_luc: string
  ket_thuc_luc: string | null
  thay_doi: Record<string, unknown> | null
  cac_buoc: AgentBuoc[]
  cau_hoi: { cau_hoi: string; cau_trich: string }[]
  tom_tat: string
  loi: string
}
export type AgentDuLieu = { lan_chay: AgentLanChay[]; de_xuat: AgentDeXuat[] }
export const layAgent = (ma: string) =>
  layHoac<AgentDuLieu, null>(`/api/goi/${encodeURIComponent(ma)}/agent`, [403, 404, 409], null)
export const layDsGoi = () => lay<GoiTomTat[]>("/api/goi")
export const layQuyTrinh = (ma: string) => lay<QuyTrinh>(`/api/goi/${encodeURIComponent(ma)}/quy-trinh`)
/** null khi người này không được xem cả hồ sơ. */
export const laySoi = (ma: string, suaDoi: boolean) =>
  layHoac<KetQuaSoi, null>(`/api/goi/${encodeURIComponent(ma)}/soi${thamSo(suaDoi)}`, 403, null)
/** Tính thử, backend không lưu gì. */
export const thuDoi = (ma: string, suaDoi: boolean, sd: Partial<SuaDoi>) =>
  ghi<DongDoi[]>(`/api/goi/${encodeURIComponent(ma)}/thu-doi${thamSo(suaDoi)}`, "POST", sd)
/** So đối thủ, gói tương tự, đối tác và bên mời thầu. `hinhThuc`, `bo` chỉ đổi cách tính, không lưu. */
export function layThamMuu(ma: string, suaDoi: boolean, { hinhThuc, bo }: { hinhThuc?: string; bo?: string } = {}) {
  const q = new URLSearchParams({ sua_doi: String(suaDoi) })
  if (hinhThuc) q.set("hinh_thuc", hinhThuc)
  if (bo) q.set("bo", bo)
  return lay<ThamMuu>(`/api/goi/${encodeURIComponent(ma)}/tham-muu?${q}`)
}
export const layNguoiDung = () => lay<NguoiDung[]>("/api/nguoi-dung")
/** Các đầu giấy tờ người này được xem, kèm tệp và nghi vấn. null khi backend chạy không có cơ sở dữ liệu. */
export const layNop = (ma: string) => layHoac<BangNop, null>(`/api/goi/${encodeURIComponent(ma)}/nop`, 409, null)
/** Các bản dự phòng dùng được cho gói. null khi backend chạy không có cơ sở dữ liệu. */
export const layThuVien = (ma: string) => layHoac<ThuVien, null>(`/api/thu-vien?goi=${encodeURIComponent(ma)}`, 409, null)
/** Quản trị tài khoản và khách chỉ xem thì không giao việc được. */
export const nhanViecDuoc = (n: NguoiDung) => !n.khoa && !["quan_tri", "khach_xem"].includes(n.vai_tro)
/** Người có thể nhận việc của gói. Rỗng khi gói đã nộp hoặc kết thúc, hay backend chạy không có cơ sở dữ liệu. */
export async function layNguoiNhanViec(ma: string): Promise<NguoiDung[]> {
  const [ds, q] = await Promise.all([
    layHoac<NguoiDung[], []>("/api/nguoi-dung", [403, 409], []),
    layHoac<QuyTrinh, null>(`/api/goi/${encodeURIComponent(ma)}/quy-trinh`, 409, null),
  ])
  if (!q || ["da_nop", "trung_thau", "truot", "bo"].includes(q.buoc)) return []
  return ds.filter(nhanViecDuoc)
}
/** null khi backend chạy không có cơ sở dữ liệu. */
export const layVaiTro = () => layHoac<BangVaiTro, null>("/api/vai-tro", 409, null)

/** Kết quả ghi: `loi` là câu tiếng Việt backend trả về (trường `loi`), null khi ghi được. */
export type KetQuaGhi<T = null> = { loi: string; du_lieu?: undefined } | { loi: null; du_lieu: T }

export async function ghi<T>(duong: string, method: "PUT" | "POST" | "DELETE", body?: unknown): Promise<KetQuaGhi<T>> {
  let r: Response
  try {
    r = await fetch(`${API}${duong}`, {
      method,
      headers: { ...(await dauPhien()), ...(body === undefined ? {} : { "content-type": "application/json" }) },
      body: body === undefined ? undefined : JSON.stringify(body),
      cache: "no-store",
    })
  } catch {
    return { loi: "Không kết nối được máy chủ" }
  }
  if (r.ok) return { loi: null, du_lieu: (r.status === 204 ? null : await r.json()) as T }
  const loi = await r
    .json()
    .then((j: { loi?: unknown }) => (typeof j.loi === "string" ? j.loi : null))
    .catch(() => null)
  return { loi: loi ?? `Máy chủ trả lỗi ${r.status}` }
}

/** Khóa là `yc.ma` cho việc, `van_de + " " + hoi_ai` cho điểm cần xác minh (cùng `data-viec` của bản Jinja). */
export const datTrangThai = (maGoi: string, khoa: string, giaTri: string) =>
  ghi<null>(`/api/goi/${encodeURIComponent(maGoi)}/trang-thai`, "PUT", { khoa, gia_tri: giaTri })

export const themGiayTo = (g: { ten: string; loai: string; cua_ai: string; het_han: string | null }) =>
  ghi<GiayTo>("/api/giay-to", "POST", g)

// Tin thầu toàn quốc do backend thu từ RSS Báo Đấu thầu.
export const layTinThau = (truyVan: string) => lay<DanhSachTin>(`/api/tin-thau${truyVan ? `?${truyVan}` : ""}`)
export const layThongKeTinThau = () => lay<ThongKeTin>("/api/tin-thau/thong-ke")

/** Trạng thái mô hình AI (không chứa khóa API). */
export const layAiTrangThai = () =>
  layHoac<{ che_do: string; mo_hinh: string; san_sang: boolean; gioi_han_ngay: number }, null>("/api/ai/trang-thai", [404, 500], null)

/** Bảng nháp yêu cầu AI và lịch sử gọi AI của gói. */
export const layAiNhap = (ma: string) =>
  layHoac<
    {
      nhap: import("@/features/yeu-cau/duyet-ai-panel").DongAiNhapUI[]
      lan_goi: import("@/features/yeu-cau/duyet-ai-panel").TomTatLanGoiUI[]
      con_luot_hom_nay: number
      gioi_han_ngay: number
    },
    null
  >(`/api/goi/${encodeURIComponent(ma)}/ai-nhap`, [403, 404, 409], null)

/** Danh sách nhân sự kèm ID để sửa/xóa. */
export const layDsNhanSu = () =>
  layHoac<{ id: number; ho_ten: string; so_dinh_danh: string | null; vai_tro: string[]; chung_chi_het_han: string | null }[], []>(
    "/api/nhan-su",
    [403, 409],
    [],
  )

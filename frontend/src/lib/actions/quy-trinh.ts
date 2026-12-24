"use server"

import { cookies } from "next/headers"
import { redirect } from "next/navigation"
import { revalidatePath } from "next/cache"

import { COOKIE_GOI, ghi, type KetQuaGhi } from "@/lib/api"

// Mọi kiểm tra quyền và giá trị nằm ở backend. Ở đây chỉ chuyển dữ liệu biểu mẫu thành JSON.

export type TrangThaiForm = { loi: string | null; luc: number } | null

const chu = (f: FormData, k: string) => String(f.get(k) ?? "").trim()
const so = (f: FormData, k: string) => Number(chu(f, k).replace(/[.,\s]/g, "") || 0)
/** Chưa chọn hoặc chọn “Chưa rõ” đều là `null`: không đoán thay người nhập. */
const coKhong = (f: FormData, k: string) => ({ co: true, khong: false })[chu(f, k)] ?? null
const goi = (ma: string) => `/api/goi/${encodeURIComponent(ma)}`

async function xong<T>(kq: Promise<KetQuaGhi<T>>): Promise<KetQuaGhi> {
  const { loi } = await kq
  if (loi !== null) return { loi }
  revalidatePath("/", "layout")
  return { loi: null, du_lieu: null }
}
const veForm = async (kq: Promise<KetQuaGhi>): Promise<TrangThaiForm> => ({ loi: (await kq).loi, luc: Date.now() })

export async function moGoi(ma: string): Promise<never> {
  ;(await cookies()).set(COOKIE_GOI, ma, { path: "/", sameSite: "lax", maxAge: 60 * 60 * 24 * 30 })
  revalidatePath("/", "layout")
  redirect("/quy-trinh")
}

export async function taoGoi(_: TrangThaiForm, f: FormData): Promise<TrangThaiForm> {
  const kq = await ghi<{ ma: string }>("/api/goi", "POST", {
    ma: chu(f, "ma"),
    ten: chu(f, "ten"),
    ben_moi_thau: chu(f, "ben_moi_thau"),
    linh_vuc: chu(f, "linh_vuc"),
    ngay_dong_thau: chu(f, "ngay_dong_thau"),
    bao_lanh_so_ngay: so(f, "bao_lanh_so_ngay"),
    bao_lanh_so_tien: so(f, "bao_lanh_so_tien"),
    gia_goi: so(f, "gia_goi"),
  })
  if (kq.loi !== null) return { loi: kq.loi, luc: Date.now() }
  return moGoi(kq.du_lieu.ma)
}

export async function chuyenBuoc(ma: string, tu: string, den: string, ghiChu: string) {
  return xong(ghi(`${goi(ma)}/chuyen-buoc`, "POST", { tu, den, ghi_chu: ghiChu }))
}

export async function themYeuCau(ma: string, _: TrangThaiForm, f: FormData): Promise<TrangThaiForm> {
  return veForm(
    xong(
      ghi(`${goi(ma)}/yeu-cau`, "POST", {
        loai: chu(f, "loai"),
        nhom: chu(f, "nhom"),
        noi_dung: chu(f, "noi_dung"),
        trang: so(f, "trang"),
        phong: chu(f, "phong"),
        giay_to: chu(f, "giay_to"),
        truoc_dong_thau: so(f, "truoc_dong_thau"),
      }),
    ),
  )
}

export async function xoaYeuCau(ma: string, yc: string) {
  return xong(ghi(`${goi(ma)}/yeu-cau/${encodeURIComponent(yc)}`, "DELETE"))
}

export async function giaoViec(ma: string, yc: string, nguoi: number) {
  return xong(ghi(`${goi(ma)}/yeu-cau/${encodeURIComponent(yc)}/phu-trach`, "PUT", { nguoi_dung_id: nguoi }))
}

export async function themThanhVien(ma: string, nguoi: number) {
  return xong(ghi(`${goi(ma)}/thanh-vien`, "POST", { nguoi_dung_id: nguoi }))
}

export async function boThanhVien(ma: string, nguoi: number) {
  return xong(ghi(`${goi(ma)}/thanh-vien/${Number(nguoi)}`, "DELETE"))
}

const thuBaoLanh = (f: FormData) => ({
  ben_thu_huong: chu(f, "ben_thu_huong"),
  so_tien: chu(f, "so_tien") ? so(f, "so_tien") : null,
  ngay_hieu_luc: chu(f, "ngay_hieu_luc") || null,
  ngay_het_han: chu(f, "ngay_het_han") || null,
  so_tien_chu: chu(f, "so_tien_chu"),
  ngay_ky: chu(f, "ngay_ky") || null,
  ngay_phat_hanh: chu(f, "ngay_phat_hanh") || null,
  du_cam_ket: coKhong(f, "du_cam_ket"),
  nguoi_ky_co_uy_quyen: coKhong(f, "nguoi_ky_co_uy_quyen"),
  nop_gap_ba: coKhong(f, "nop_gap_ba"),
})

export async function luuBaoLanh(ma: string, _: TrangThaiForm, f: FormData): Promise<TrangThaiForm> {
  return veForm(xong(ghi(`${goi(ma)}/bao-lanh`, "PUT", thuBaoLanh(f))))
}

/** Người nộp xác nhận số máy đọc từ thư bảo lãnh trong tệp. */
export async function kiemSoBaoLanh(tep: number, _: TrangThaiForm, f: FormData): Promise<TrangThaiForm> {
  return veForm(xong(ghi(`/api/tep/${Number(tep)}/so-lieu`, "PUT", { bao_lanh: thuBaoLanh(f) })))
}

/** Người nộp xác nhận hạn của giấy tờ. Để trống ngày thì phải chọn không thời hạn. */
export async function kiemSoHan(tep: number, _: TrangThaiForm, f: FormData): Promise<TrangThaiForm> {
  return veForm(
    xong(ghi(`/api/tep/${Number(tep)}/so-lieu`, "PUT", { het_han: chu(f, "het_han") || null, khong_thoi_han: chu(f, "khong_thoi_han") === "co" })),
  )
}

export async function traLoiNghiVan(id: number, traLoi: string) {
  return xong(ghi(`/api/nghi-van/${Number(id)}`, "PUT", { tra_loi: String(traLoi) }))
}

/** `tep` là bản người duyệt đang xem; đã có bản mới hơn thì backend từ chối. */
export async function duyetGiayTo(ma: string, yc: string, tep: number) {
  return xong(ghi(`${goi(ma)}/yeu-cau/${encodeURIComponent(yc)}/duyet`, "PUT", { tep_id: Number(tep), dat: true }))
}

export async function traLaiGiayTo(ma: string, yc: string, tep: number, _: TrangThaiForm, f: FormData): Promise<TrangThaiForm> {
  return veForm(xong(ghi(`${goi(ma)}/yeu-cau/${encodeURIComponent(yc)}/duyet`, "PUT", { tep_id: Number(tep), dat: false, ghi_chu: chu(f, "ghi_chu") })))
}

export async function xacNhanGiayTo(id: number) {
  return xong(ghi(`/api/giay-to/${Number(id)}/xac-nhan`, "PUT"))
}

export async function themNguoiDung(_: TrangThaiForm, f: FormData): Promise<TrangThaiForm> {
  return veForm(
    xong(
      ghi("/api/nguoi-dung", "POST", {
        ten_dang_nhap: chu(f, "ten_dang_nhap"),
        ho_ten: chu(f, "ho_ten"),
        phong: chu(f, "phong"),
        vai_tro: chu(f, "vai_tro"),
        mat_khau: String(f.get("mat_khau") ?? ""),
      }),
    ),
  )
}

export async function suaNguoiDung(id: number, _: TrangThaiForm, f: FormData): Promise<TrangThaiForm> {
  return veForm(
    xong(
      ghi(`/api/nguoi-dung/${Number(id)}`, "PUT", {
        phong: chu(f, "phong"),
        vai_tro: chu(f, "vai_tro"),
        khoa: chu(f, "khoa") === "co",
        mat_khau: String(f.get("mat_khau") ?? "") || null,
      }),
    ),
  )
}

/** Trả về mã bản vừa thêm để tải tệp lên tiếp. */
export async function themBanDuPhong(ma: string, f: FormData): Promise<KetQuaGhi<{ id: number }>> {
  const kq = await ghi<{ id: number }>("/api/thu-vien", "POST", {
    loai: chu(f, "loai"),
    giay_to: chu(f, "giay_to"),
    goi: chu(f, "pham_vi") === "moi_goi" ? null : ma,
    dung_khi: chu(f, "dung_khi"),
    het_han: chu(f, "het_han") || null,
    nguoi_dung_id: so(f, "nguoi") || null,
    han: chu(f, "han") || null,
  })
  if (kq.loi === null) revalidatePath("/", "layout")
  return kq
}

/** `maBam` là tệp người duyệt đang xem; tệp đã thay thì backend từ chối. */
export async function duyetBanDuPhong(id: number, maBam: string) {
  return xong(ghi(`/api/thu-vien/${Number(id)}/duyet`, "PUT", { ma_bam: maBam, dat: true }))
}

export async function traLaiBanDuPhong(id: number, maBam: string, _: TrangThaiForm, f: FormData): Promise<TrangThaiForm> {
  return veForm(xong(ghi(`/api/thu-vien/${Number(id)}/duyet`, "PUT", { ma_bam: maBam, dat: false, ghi_chu: chu(f, "ghi_chu") })))
}

export async function xoaBanDuPhong(id: number) {
  return xong(ghi(`/api/thu-vien/${Number(id)}`, "DELETE"))
}

/** Lấy bản dự phòng ra dùng: thành một lần nộp mới, máy soi lại từ đầu. */
export async function thayBangDuPhong(ma: string, yc: string, id: number) {
  return xong(ghi(`${goi(ma)}/yeu-cau/${encodeURIComponent(yc)}/thay`, "POST", { thu_vien_id: Number(id) }))
}

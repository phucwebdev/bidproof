import type { Quyen } from "@/lib/types"
import {
  BriefcaseBusinessIcon,
  BuildingIcon,
  CalculatorIcon,
  CalendarDaysIcon,
  ChartColumnIcon,
  FolderArchiveIcon,
  LayoutDashboardIcon,
  ListChecksIcon,
  ListTodoIcon,
  RadioTowerIcon,
  ReceiptTextIcon,
  ShieldCheckIcon,
  TriangleAlertIcon,
  UserCogIcon,
  UsersIcon,
  WorkflowIcon,
  type LucideIcon,
} from "lucide-react"

export type DemKey = "viec" | "ra_soat" | "nghi_van"

export interface NavItem {
  href: string
  title: string
  icon: LucideIcon
  dem?: DemKey
  /** Có một trong các quyền này thì mở được trang. */
  quyen: Quyen[]
  /** Phòng này luôn mở được, dù không có quyền ở trên. */
  phong?: string
}

// Người làm trong gói thầu: xem cả hồ sơ, hoặc chỉ việc phòng mình.
const TRONG_GOI: Quyen[] = ["xem_ca_ho_so", "viec_phong_minh"]

export const NAV: { label?: string; items: NavItem[] }[] = [
  {
    items: [
      { href: "/tong-quan", title: "Tổng quan", icon: LayoutDashboardIcon, quyen: ["xem_ca_ho_so"] },
      { href: "/goi-thau", title: "Gói thầu", icon: BriefcaseBusinessIcon, quyen: TRONG_GOI },
      { href: "/quy-trinh", title: "Quy trình", icon: WorkflowIcon, quyen: TRONG_GOI },
    ],
  },
  {
    label: "Hồ sơ",
    items: [
      { href: "/yeu-cau", title: "Yêu cầu", icon: ListChecksIcon, quyen: TRONG_GOI },
      { href: "/viec", title: "Việc", icon: ListTodoIcon, dem: "viec", quyen: TRONG_GOI },
      { href: "/lich", title: "Lịch", icon: CalendarDaysIcon, quyen: TRONG_GOI },
      { href: "/nhan-su", title: "Nhân sự", icon: UsersIcon, quyen: ["xem_ca_ho_so"], phong: "Nhân sự" },
      { href: "/ra-soat", title: "Bảo lãnh", icon: ShieldCheckIcon, dem: "ra_soat", quyen: ["xem_ca_ho_so", "sua_bao_lanh"] },
    ],
  },
  {
    label: "Tìm hiểu",
    items: [
      { href: "/thi-truong", title: "Thị trường", icon: ChartColumnIcon, quyen: TRONG_GOI },
      { href: "/tin-thau", title: "Tin thầu", icon: RadioTowerIcon, quyen: TRONG_GOI },
      { href: "/ben-moi-thau", title: "Bên mời thầu", icon: BuildingIcon, quyen: TRONG_GOI },
      { href: "/du-tru", title: "Dự trù", icon: CalculatorIcon, quyen: ["xem_gia"] },
      { href: "/bao-gia", title: "Báo giá", icon: ReceiptTextIcon, quyen: ["xem_gia"] },
      { href: "/xac-minh", title: "Xác minh", icon: TriangleAlertIcon, dem: "nghi_van", quyen: ["xem_ca_ho_so", "xem_gia"] },
    ],
  },
  {
    label: "Công ty",
    items: [
      { href: "/kho", title: "Giấy tờ", icon: FolderArchiveIcon, quyen: TRONG_GOI },
      { href: "/thanh-vien", title: "Thành viên", icon: UserCogIcon, quyen: ["quan_ly_nguoi_dung", "phan_cong"] },
    ],
  },
]

export const TEN_TRANG: Record<string, string> = Object.fromEntries(
  NAV.flatMap((g) => g.items).map((i) => [i.href, i.title]),
)

type NguoiXem = { quyen: Quyen[]; phong: string }

const moDuoc = (i: NavItem, t: NguoiXem) => i.quyen.some((q) => t.quyen.includes(q)) || i.phong === t.phong

/** Thanh bên chỉ hiện trang người này mở được. */
export const navCua = (t: NguoiXem) => NAV.map((g) => ({ ...g, items: g.items.filter((i) => moDuoc(i, t)) })).filter((g) => g.items.length > 0)

/** Đường dẫn không có trong thanh bên thì không chặn ở đây. */
export function duocMo(duong: string, t: NguoiXem) {
  const i = NAV.flatMap((g) => g.items).find((x) => duong === x.href || duong.startsWith(`${x.href}/`))
  return !i || moDuoc(i, t)
}

/** Trang mở ra sau khi đăng nhập. */
export const trangDau = (t: NguoiXem) => (duocMo("/tong-quan", t) ? "/tong-quan" : duocMo("/viec", t) ? "/viec" : "/thanh-vien")

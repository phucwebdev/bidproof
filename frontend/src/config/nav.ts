import {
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
  UsersIcon,
  type LucideIcon,
} from "lucide-react"

export type DemKey = "viec" | "ra_soat" | "nghi_van"

export interface NavItem {
  href: string
  title: string
  icon: LucideIcon
  dem?: DemKey
}

export const NAV: { label?: string; items: NavItem[] }[] = [
  { items: [{ href: "/tong-quan", title: "Tổng quan", icon: LayoutDashboardIcon }] },
  {
    label: "Hồ sơ dự thầu",
    items: [
      { href: "/yeu-cau", title: "Bảng yêu cầu", icon: ListChecksIcon },
      { href: "/viec", title: "Việc của tôi", icon: ListTodoIcon, dem: "viec" },
      { href: "/lich", title: "Lịch hạn", icon: CalendarDaysIcon },
      { href: "/nhan-su", title: "Xếp nhân sự", icon: UsersIcon },
      { href: "/ra-soat", title: "Rà soát bảo lãnh", icon: ShieldCheckIcon, dem: "ra_soat" },
    ],
  },
  {
    label: "Tìm hiểu gói thầu",
    items: [
      { href: "/thi-truong", title: "Thị trường", icon: ChartColumnIcon },
      { href: "/tin-thau", title: "Tin thầu toàn quốc", icon: RadioTowerIcon },
      { href: "/ben-moi-thau", title: "Bên mời thầu", icon: BuildingIcon },
      { href: "/du-tru", title: "Dự trù chi phí", icon: CalculatorIcon },
      { href: "/bao-gia", title: "Báo giá đối tác", icon: ReceiptTextIcon },
      { href: "/xac-minh", title: "Cần xác minh", icon: TriangleAlertIcon, dem: "nghi_van" },
    ],
  },
  { label: "Công ty", items: [{ href: "/kho", title: "Kho giấy tờ", icon: FolderArchiveIcon }] },
]

export const TEN_TRANG: Record<string, string> = Object.fromEntries(
  NAV.flatMap((g) => g.items).map((i) => [i.href, i.title]),
)

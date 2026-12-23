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
    label: "Hồ sơ",
    items: [
      { href: "/yeu-cau", title: "Yêu cầu", icon: ListChecksIcon },
      { href: "/viec", title: "Việc", icon: ListTodoIcon, dem: "viec" },
      { href: "/lich", title: "Lịch", icon: CalendarDaysIcon },
      { href: "/nhan-su", title: "Nhân sự", icon: UsersIcon },
      { href: "/ra-soat", title: "Bảo lãnh", icon: ShieldCheckIcon, dem: "ra_soat" },
    ],
  },
  {
    label: "Tìm hiểu",
    items: [
      { href: "/thi-truong", title: "Thị trường", icon: ChartColumnIcon },
      { href: "/tin-thau", title: "Tin thầu", icon: RadioTowerIcon },
      { href: "/ben-moi-thau", title: "Bên mời thầu", icon: BuildingIcon },
      { href: "/du-tru", title: "Dự trù", icon: CalculatorIcon },
      { href: "/bao-gia", title: "Báo giá", icon: ReceiptTextIcon },
      { href: "/xac-minh", title: "Xác minh", icon: TriangleAlertIcon, dem: "nghi_van" },
    ],
  },
  { label: "Công ty", items: [{ href: "/kho", title: "Giấy tờ", icon: FolderArchiveIcon }] },
]

export const TEN_TRANG: Record<string, string> = Object.fromEntries(
  NAV.flatMap((g) => g.items).map((i) => [i.href, i.title]),
)

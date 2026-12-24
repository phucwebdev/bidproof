import type { Quyen } from "@/lib/types"
import {
  BriefcaseBusinessIcon,
  ChartColumnIcon,
  FolderArchiveIcon,
  LifeBuoyIcon,
  ListChecksIcon,
  ListTodoIcon,
  RadioTowerIcon,
  ScanSearchIcon,
  ShuffleIcon,
  UserCogIcon,
  UsersIcon,
  WorkflowIcon,
  type LucideIcon,
} from "lucide-react"

export type DemKey = "viec" | "do"

export interface TrangCon {
  href: string
  title: string
  /** Có một trong các quyền này thì mở được trang. */
  quyen: Quyen[]
  /** Phòng này luôn mở được, dù không có quyền ở trên. */
  phong?: string
}

export interface NavItem extends TrangCon {
  icon: LucideIcon
  dem?: DemKey
}

// Người làm trong gói thầu: xem cả hồ sơ, hoặc chỉ việc phòng mình.
const TRONG_GOI: Quyen[] = ["xem_ca_ho_so", "viec_phong_minh"]

export const NAV: { label?: string; items: NavItem[] }[] = [
  {
    items: [
      { href: "/soi-ho-so", title: "Soi hồ sơ", icon: ScanSearchIcon, dem: "do", quyen: ["xem_ca_ho_so"] },
      { href: "/viec", title: "Việc", icon: ListTodoIcon, dem: "viec", quyen: TRONG_GOI },
      { href: "/thay-doi", title: "Thay đổi", icon: ShuffleIcon, quyen: ["xem_ca_ho_so"] },
      { href: "/thu-vien", title: "Thư viện đề phòng", icon: LifeBuoyIcon, quyen: TRONG_GOI },
    ],
  },
  {
    label: "Hồ sơ",
    items: [
      { href: "/goi-thau", title: "Gói thầu", icon: BriefcaseBusinessIcon, quyen: TRONG_GOI },
      { href: "/quy-trinh", title: "Quy trình", icon: WorkflowIcon, quyen: TRONG_GOI },
      { href: "/yeu-cau", title: "Yêu cầu", icon: ListChecksIcon, quyen: TRONG_GOI },
      { href: "/nhan-su", title: "Nhân sự", icon: UsersIcon, quyen: ["xem_ca_ho_so"], phong: "Nhân sự" },
    ],
  },
  {
    label: "Tra cứu",
    items: [
      { href: "/tim-hieu", title: "Tìm hiểu", icon: ChartColumnIcon, quyen: TRONG_GOI },
      { href: "/tin-thau", title: "Tin thầu", icon: RadioTowerIcon, quyen: TRONG_GOI },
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

/** Bốn tab của trang Tìm hiểu. */
export const TIM_HIEU: TrangCon[] = [
  { href: "/tim-hieu/thi-truong", title: "Thị trường", quyen: TRONG_GOI },
  { href: "/tim-hieu/ben-moi-thau", title: "Bên mời thầu", quyen: TRONG_GOI },
  { href: "/tim-hieu/du-tru", title: "Dự trù", quyen: ["xem_gia"] },
  { href: "/tim-hieu/bao-gia", title: "Báo giá", quyen: ["xem_gia"] },
]

/** Trang mở từ trang khác, không có trong thanh bên nhưng vẫn kiểm quyền. */
const TRANG_CON: TrangCon[] = [{ href: "/ra-soat", title: "Bảo lãnh", quyen: ["xem_ca_ho_so", "sua_bao_lanh"] }, ...TIM_HIEU]

type NguoiXem = { quyen: Quyen[]; phong: string }

export const moDuoc = (i: TrangCon, t: NguoiXem) => i.quyen.some((q) => t.quyen.includes(q)) || i.phong === t.phong

/** Thanh bên chỉ hiện trang người này mở được. */
export const navCua = (t: NguoiXem) => NAV.map((g) => ({ ...g, items: g.items.filter((i) => moDuoc(i, t)) })).filter((g) => g.items.length > 0)

/** Đường dẫn không khai báo ở trên thì không chặn ở đây. Trang con xét trước trang cha. */
export function duocMo(duong: string, t: NguoiXem) {
  const i = [...TRANG_CON, ...NAV.flatMap((g) => g.items)].find((x) => duong === x.href || duong.startsWith(`${x.href}/`))
  return !i || moDuoc(i, t)
}

/** Trang mở ra sau khi đăng nhập: người xem cả hồ sơ thấy chỗ bị khoanh, người làm giấy tờ thấy việc của mình. */
export const trangDau = (t: NguoiXem) => ["/soi-ho-so", "/viec"].find((h) => duocMo(h, t)) ?? "/thanh-vien"

export const TEN_TIM_HIEU: Record<string, string> = Object.fromEntries(TIM_HIEU.map((x) => [x.href, x.title]))

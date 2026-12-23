"use client"

import Image from "next/image"
import Link from "next/link"
import { usePathname } from "next/navigation"

import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupContent,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuBadge,
  SidebarMenuButton,
  SidebarMenuItem,
  useSidebar,
} from "@/components/ui/sidebar"
import { navCua, type DemKey } from "@/config/nav"
import type { Toi } from "@/lib/types"

export function AppSidebar({
  goi,
  dem,
  toi,
  cuoi,
}: {
  goi: { ten: string; ma: string }
  dem: Record<DemKey, number>
  toi: Pick<Toi, "quyen" | "phong">
  /** Khối cuối thanh bên: người đang đăng nhập. */
  cuoi?: React.ReactNode
}) {
  const pathname = usePathname()
  const { setOpenMobile } = useSidebar()

  return (
    <Sidebar collapsible="icon" variant="inset">
      <SidebarHeader>
        <SidebarMenu>
          <SidebarMenuItem>
            <SidebarMenuButton size="lg" asChild tooltip="BidProof">
              <Link href="/tong-quan" onClick={() => setOpenMobile(false)}>
                <span className="flex size-8 shrink-0 items-center justify-center rounded-lg bg-white ring-1 ring-border">
                  <Image src="/logo.svg" alt="" width={20} height={20} />
                </span>
                <span className="flex min-w-0 flex-col leading-tight">
                  <span className="font-heading truncate text-[15px] font-semibold">BidProof</span>
                  <span className="truncate text-xs text-muted-foreground">Hồ sơ dự thầu</span>
                </span>
              </Link>
            </SidebarMenuButton>
          </SidebarMenuItem>
        </SidebarMenu>
      </SidebarHeader>

      <SidebarContent>
        {navCua(toi).map((nhom, i) => (
          <SidebarGroup key={i}>
            {nhom.label && <SidebarGroupLabel>{nhom.label}</SidebarGroupLabel>}
            <SidebarGroupContent>
              <SidebarMenu>
                {nhom.items.map((it) => {
                  const active = pathname.startsWith(it.href)
                  const so = it.dem ? dem[it.dem] : 0
                  return (
                    <SidebarMenuItem key={it.href}>
                      <SidebarMenuButton
                        asChild
                        isActive={active}
                        tooltip={it.title}
                        className="text-sidebar-foreground/80 data-active:bg-sidebar-accent data-active:text-foreground data-active:shadow-[0_1px_2px_oklch(0.25_0.05_262/0.08)] data-active:ring-1 data-active:ring-border data-active:[&_svg]:text-primary"
                      >
                        <Link href={it.href} onClick={() => setOpenMobile(false)} aria-current={active ? "page" : undefined}>
                          <it.icon />
                          <span>{it.title}</span>
                        </Link>
                      </SidebarMenuButton>
                      {so > 0 && (
                        <SidebarMenuBadge className="rounded-full bg-primary/10 px-1.5 text-[11px] text-primary peer-data-active/menu-button:text-primary peer-hover/menu-button:text-primary">
                          {so}
                        </SidebarMenuBadge>
                      )}
                    </SidebarMenuItem>
                  )
                })}
              </SidebarMenu>
            </SidebarGroupContent>
          </SidebarGroup>
        ))}
      </SidebarContent>

      <SidebarFooter>
        <SidebarMenu>
          <SidebarMenuItem>
            <SidebarMenuButton size="lg" asChild tooltip={goi.ten}>
              <Link href="/tong-quan" onClick={() => setOpenMobile(false)}>
                <span className="font-heading flex size-8 shrink-0 items-center justify-center rounded-lg bg-primary/10 text-xs font-semibold text-primary">
                  GT
                </span>
                <span className="flex min-w-0 flex-1 flex-col leading-tight">
                  <span className="truncate text-sm font-medium">{goi.ten}</span>
                  <span className="truncate text-xs text-muted-foreground">Mã {goi.ma}</span>
                </span>
              </Link>
            </SidebarMenuButton>
          </SidebarMenuItem>
          {cuoi}
        </SidebarMenu>
      </SidebarFooter>
    </Sidebar>
  )
}

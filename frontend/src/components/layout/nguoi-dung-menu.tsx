"use client"

import { LogOutIcon } from "lucide-react"

import { SidebarMenuButton, SidebarMenuItem } from "@/components/ui/sidebar"
import { dangXuat } from "@/lib/actions/phien"

/** Người đang đăng nhập và nút đăng xuất, ở cuối thanh bên. */
export function NguoiDungMenu({ hoTen, vaiTro, coPhien }: { hoTen: string; vaiTro: string; coPhien: boolean }) {
  return (
    <>
      <SidebarMenuItem className="px-2 py-1 leading-tight group-data-[collapsible=icon]:hidden">
        <span className="block truncate text-sm font-medium">{hoTen}</span>
        <span className="block truncate text-xs text-muted-foreground">{vaiTro}</span>
      </SidebarMenuItem>
      {coPhien && (
        <SidebarMenuItem>
          <form action={dangXuat}>
            <SidebarMenuButton type="submit" tooltip={`Đăng xuất ${hoTen}`}>
              <LogOutIcon />
              <span>Đăng xuất</span>
            </SidebarMenuButton>
          </form>
        </SidebarMenuItem>
      )}
    </>
  )
}

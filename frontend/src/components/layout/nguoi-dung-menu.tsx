"use client"

import { KeyRoundIcon, LogOutIcon } from "lucide-react"

import { FormDialog, OChu } from "@/components/shared/form-dialog"
import { Button } from "@/components/ui/button"
import { SidebarMenuItem } from "@/components/ui/sidebar"
import { dangXuat, doiMatKhau } from "@/lib/actions/phien"

/** Người đang đăng nhập và các nút của tài khoản, ở cuối thanh bên. */
export function NguoiDungMenu({ hoTen, vaiTro, coPhien, chiXem }: { hoTen: string; vaiTro: string; coPhien: boolean; chiXem: boolean }) {
  return (
    <SidebarMenuItem className="flex items-center gap-1 py-1 pl-2 group-data-[collapsible=icon]:flex-col group-data-[collapsible=icon]:pl-0">
      <span className="min-w-0 flex-1 leading-tight group-data-[collapsible=icon]:hidden">
        <span className="block truncate text-sm font-medium">{hoTen}</span>
        <span className="block truncate text-xs text-muted-foreground">{vaiTro}</span>
      </span>
      {coPhien && (
        <>
          {!chiXem && (
            <FormDialog
              trigger={
                <Button variant="ghost" size="icon-sm" aria-label="Đổi mật khẩu" title="Đổi mật khẩu">
                  <KeyRoundIcon />
                </Button>
              }
              title="Đổi mật khẩu"
              nut="Đổi mật khẩu"
              action={doiMatKhau}
              xong="Đã đổi mật khẩu"
            >
              <OChu label="Mật khẩu đang dùng" name="cu" type="password" autoComplete="current-password" required maxLength={200} />
              <OChu label="Mật khẩu mới (từ 10 ký tự)" name="moi" type="password" autoComplete="new-password" required minLength={10} maxLength={200} />
              <OChu label="Nhập lại mật khẩu mới" name="nhap_lai" type="password" autoComplete="new-password" required minLength={10} maxLength={200} />
            </FormDialog>
          )}
          <form action={dangXuat}>
            <Button type="submit" variant="ghost" size="icon-sm" aria-label="Đăng xuất" title="Đăng xuất">
              <LogOutIcon />
            </Button>
          </form>
        </>
      )}
    </SidebarMenuItem>
  )
}

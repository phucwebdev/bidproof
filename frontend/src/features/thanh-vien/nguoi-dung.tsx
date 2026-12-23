"use client"

import { PlusIcon } from "lucide-react"

import { FormDialog, OChon, OChu } from "@/components/shared/form-dialog"
import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { suaNguoiDung, themNguoiDung } from "@/lib/actions/quy-trinh"
import type { BangVaiTro, NguoiDung } from "@/lib/types"

const phongChon = (b: BangVaiTro) => b.phong.map((p) => ({ ma: p, ten: p }))

export function ThemNguoiDung({ bang }: { bang: BangVaiTro }) {
  return (
    <FormDialog
      trigger={
        <Button>
          <PlusIcon data-icon="inline-start" />
          Thêm tài khoản
        </Button>
      }
      title="Thêm tài khoản"
      nut="Thêm tài khoản"
      action={themNguoiDung}
    >
      <OChu label="Họ tên" name="ho_ten" required maxLength={100} />
      <OChu label="Tên đăng nhập" name="ten_dang_nhap" required minLength={3} maxLength={40} autoCapitalize="none" spellCheck={false} placeholder="nguyenvanan" />
      <OChon label="Phòng" name="phong" options={phongChon(bang)} />
      <OChon label="Vai trò" name="vai_tro" options={bang.vai_tro} />
      <OChu label="Mật khẩu (từ 10 ký tự)" name="mat_khau" type="password" autoComplete="new-password" required minLength={10} maxLength={200} />
    </FormDialog>
  )
}

export function BangNguoiDung({ ds, bang, sua, toiId }: { ds: NguoiDung[]; bang: BangVaiTro | null; sua: boolean; toiId: number }) {
  return (
    <Card className="py-0">
      <Table>
        <TableHeader className="bg-muted/50">
          <TableRow>
            <TableHead className="pl-4">Người dùng</TableHead>
            <TableHead className="hidden sm:table-cell">Phòng</TableHead>
            <TableHead>Vai trò</TableHead>
            <TableHead className="hidden pr-4 md:table-cell">Tình trạng</TableHead>
            {sua && (
              <TableHead className="w-16 pr-4">
                <span className="sr-only">Sửa</span>
              </TableHead>
            )}
          </TableRow>
        </TableHeader>
        <TableBody>
          {ds.map((n) => (
            <TableRow key={n.id}>
              <TableCell className="pl-4 align-top whitespace-normal">
                <div className="font-medium">
                  {n.ho_ten}
                  {n.id === toiId && " (bạn)"}
                </div>
                <div className="text-xs break-all text-muted-foreground">{n.ten_dang_nhap}</div>
              </TableCell>
              <TableCell className="hidden align-top sm:table-cell">{n.phong}</TableCell>
              <TableCell className="align-top whitespace-normal">{n.ten_vai_tro}</TableCell>
              <TableCell className="hidden pr-4 align-top md:table-cell">{n.khoa ? "Đã khóa" : n.co_mat_khau ? "Đang dùng" : "Chưa có mật khẩu"}</TableCell>
              {sua && (
                <TableCell className="pr-4 text-right align-top">
                  {bang && (
                    <FormDialog
                      trigger={
                        <Button variant="outline" size="sm" aria-label={`Sửa tài khoản ${n.ho_ten}`}>
                          Sửa
                        </Button>
                      }
                      title={`Sửa tài khoản ${n.ho_ten}`}
                      description="Khóa tài khoản hoặc đổi mật khẩu thì người này bị đăng xuất ngay."
                      nut="Lưu"
                      action={suaNguoiDung.bind(null, n.id)}
                    >
                      <OChon label="Phòng" name="phong" options={phongChon(bang)} defaultValue={n.phong} />
                      <OChon label="Vai trò" name="vai_tro" options={bang.vai_tro} defaultValue={n.vai_tro} />
                      <OChon
                        label="Tình trạng"
                        name="khoa"
                        options={[
                          { ma: "khong", ten: "Đang dùng" },
                          { ma: "co", ten: "Khóa" },
                        ]}
                        defaultValue={n.khoa ? "co" : "khong"}
                      />
                      <OChu label="Mật khẩu mới (để trống thì giữ nguyên)" name="mat_khau" type="password" autoComplete="new-password" minLength={10} maxLength={200} />
                    </FormDialog>
                  )}
                </TableCell>
              )}
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </Card>
  )
}

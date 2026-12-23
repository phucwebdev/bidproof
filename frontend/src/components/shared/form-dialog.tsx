"use client"

import * as React from "react"
import { toast } from "sonner"

import { Button } from "@/components/ui/button"
import { Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger } from "@/components/ui/dialog"
import { Field, FieldError, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { useLuu } from "@/hooks/use-luu"
import type { TrangThaiForm } from "@/lib/actions/quy-trinh"

/** Biểu mẫu trong hộp thoại: gửi được thì đóng, lỗi thì giữ nguyên chữ đã nhập và hiện câu lỗi. */
export function FormDialog({
  trigger,
  title,
  description,
  nut,
  action,
  xong,
  children,
}: {
  trigger: React.ReactNode
  title: string
  description?: string
  nut: string
  action: (s: TrangThaiForm, f: FormData) => Promise<TrangThaiForm>
  /** Câu báo khi lưu xong, dùng khi trên trang không thấy gì đổi. */
  xong?: string
  children: React.ReactNode
}) {
  const [mo, setMo] = React.useState(false)
  const [loi, setLoi] = React.useState<string | null>(null)
  const [dangGui, startTransition] = useLuu()

  // Không dùng <form action>: React xóa trắng các ô sau khi gửi, kể cả khi máy chủ báo lỗi.
  const gui = (e: React.FormEvent<HTMLFormElement>) => {
    e.preventDefault()
    const f = new FormData(e.currentTarget)
    setLoi(null)
    startTransition(async () => {
      const kq = await action(null, f)
      if (kq?.loi) setLoi(kq.loi)
      else {
        setMo(false)
        if (xong) toast.success(xong)
      }
    })
  }

  return (
    <Dialog
      open={mo}
      onOpenChange={(v) => {
        setMo(v)
        setLoi(null)
      }}
    >
      <DialogTrigger asChild>{trigger}</DialogTrigger>
      <DialogContent className="max-h-[calc(100dvh-2rem)] overflow-y-auto">
        <DialogHeader>
          <DialogTitle>{title}</DialogTitle>
          {description ? <DialogDescription>{description}</DialogDescription> : <DialogDescription className="sr-only">{title}</DialogDescription>}
        </DialogHeader>
        <form
          onSubmit={gui}
          // Ô chọn của Radix giấu thẻ select thật, trình duyệt không chỉ được chỗ thiếu.
          onInvalidCapture={(e) => e.target instanceof HTMLSelectElement && setLoi("Còn ô chưa chọn")}
          className="flex flex-col gap-5">
          <FieldGroup>{children}</FieldGroup>
          {loi && <FieldError role="alert">{loi}</FieldError>}
          <DialogFooter>
            <DialogClose asChild>
              <Button type="button" variant="outline">
                Hủy
              </Button>
            </DialogClose>
            <Button type="submit" disabled={dangGui}>
              {dangGui ? "Đang lưu" : nut}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  )
}

export function OChu({ label, name, ...props }: { label: string; name: string } & React.ComponentProps<typeof Input>) {
  const id = React.useId()
  return (
    <Field>
      <FieldLabel htmlFor={id}>{label}</FieldLabel>
      <Input id={id} name={name} autoComplete="off" {...props} />
    </Field>
  )
}

export function OChon({
  label,
  name,
  options,
  defaultValue,
  placeholder = "Chọn",
}: {
  label: string
  name: string
  options: { ma: string; ten: string }[]
  defaultValue?: string
  placeholder?: string
}) {
  const id = React.useId()
  return (
    <Field>
      <FieldLabel htmlFor={id}>{label}</FieldLabel>
      <Select name={name} defaultValue={defaultValue} required>
        <SelectTrigger id={id} className="w-full">
          <SelectValue placeholder={placeholder} />
        </SelectTrigger>
        <SelectContent>
          <SelectGroup>
            {options.map((o) => (
              <SelectItem key={o.ma} value={o.ma}>
                {o.ten}
              </SelectItem>
            ))}
          </SelectGroup>
        </SelectContent>
      </Select>
    </Field>
  )
}

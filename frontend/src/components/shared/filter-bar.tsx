"use client"

import { SearchIcon, XIcon, type LucideIcon } from "lucide-react"

import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from "@/components/ui/input-group"
import { Select, SelectContent, SelectGroup, SelectItem, SelectLabel, SelectTrigger, SelectValue } from "@/components/ui/select"
import { cn } from "@/lib/utils"

export const TAT_CA = "__tat_ca__"

export function SearchInput({
  value,
  onChange,
  placeholder,
  label = "Tìm",
}: {
  value: string
  onChange: (v: string) => void
  placeholder: string
  label?: string
}) {
  return (
    <InputGroup className="w-full sm:w-auto sm:max-w-60 sm:min-w-44 sm:flex-1">
      <InputGroupAddon>
        <SearchIcon />
      </InputGroupAddon>
      <InputGroupInput
        type="search"
        aria-label={label}
        placeholder={placeholder}
        value={value}
        onChange={(e) => onChange(e.target.value)}
      />
      {value && (
        <InputGroupAddon align="inline-end">
          <InputGroupButton size="icon-xs" aria-label="Xóa tìm kiếm" onClick={() => onChange("")}>
            <XIcon />
          </InputGroupButton>
        </InputGroupAddon>
      )}
    </InputGroup>
  )
}

export interface LuaChon {
  value: string
  label: string
  /** Số mục, hiện bên phải nhãn. */
  so?: number
}

/** Dropdown lọc: chưa chọn thì hiện tên bộ lọc, đã chọn thì chỉ hiện giá trị. `options` là danh sách phẳng, hoặc `nhom` là các nhóm có tiêu đề. Giá trị rỗng nghĩa là không lọc. */
export function FilterSelect({
  label,
  value,
  onChange,
  options = [],
  nhom,
  tatCa = "Tất cả",
  icon: Icon,
  className,
}: {
  label: string
  value: string
  onChange: (v: string) => void
  options?: (string | LuaChon)[]
  nhom?: { ten: string; options: LuaChon[] }[]
  /** Nhãn của mục không lọc; null thì bắt buộc chọn một mục. */
  tatCa?: string | null
  /** Biểu tượng nói thay tên bộ lọc khi luôn có giá trị, ví dụ Gom theo. */
  icon?: LucideIcon
  className?: string
}) {
  const ds = (nhom ?? [{ ten: "", options }]).map((n) => ({
    ten: n.ten,
    options: (n.options as (string | LuaChon)[]).map((o) => (typeof o === "string" ? { value: o, label: o } : o)),
  }))
  const nhanChon = ds.flatMap((n) => n.options).find((o) => o.value === value)?.label ?? value
  return (
    <Select value={value || TAT_CA} onValueChange={(v) => onChange(v === TAT_CA ? "" : v)}>
      <SelectTrigger
        aria-label={nhanChon ? `${label}: ${nhanChon}` : label}
        title={label}
        className={cn("w-full min-w-0 text-[13px] sm:w-auto sm:min-w-32", value && tatCa !== null && "border-primary", className)}
      >
        <span className="flex min-w-0 items-center gap-1.5 overflow-hidden">
          {Icon && <Icon aria-hidden className="size-4 shrink-0 text-muted-foreground" />}
          <span className="truncate">
            <SelectValue>{nhanChon || label}</SelectValue>
          </span>
        </span>
      </SelectTrigger>
      <SelectContent position="popper" align="start" className="max-h-96">
        {tatCa !== null && (
          <SelectGroup>
            <SelectItem value={TAT_CA}>{tatCa}</SelectItem>
          </SelectGroup>
        )}
        {ds.map((n) => (
          <SelectGroup key={n.ten}>
            {n.ten && <SelectLabel>{n.ten}</SelectLabel>}
            {n.options.map((o: LuaChon) => (
              <SelectItem key={o.value} value={o.value}>
                {o.label}
                {o.so != null && <span className="so text-muted-foreground">{o.so}</span>}
              </SelectItem>
            ))}
          </SelectGroup>
        ))}
      </SelectContent>
    </Select>
  )
}

/** Thanh công cụ và các khung bảng bên dưới, cách đều nhau. */
export const KHUNG_BANG = "flex flex-col gap-4"

/** Thanh công cụ nằm giữa hai đường kẻ: `trai` là nút xuất, cách gom; bên phải là ô tìm và các bộ lọc. */
export function FilterBar({ trai, children }: { trai?: React.ReactNode; children: React.ReactNode }) {
  return (
    <div className="grid grid-cols-2 gap-2 border-y py-3 sm:flex sm:flex-row sm:flex-wrap sm:items-center *:data-[slot=input-group]:col-span-2">
      {trai && <div className="col-span-2 flex gap-2 sm:mr-auto">{trai}</div>}
      {children}
    </div>
  )
}

/** Khi bộ lọc làm danh sách ngắn đi: số đang hiện trên tổng. */
export function SoDong({ hien, tong }: { hien: number; tong: number }) {
  if (hien === tong) return null
  return (
    <p className="so text-[13px] text-muted-foreground" aria-label={`Đang hiện ${hien} trên ${tong}`}>
      Tổng số: <span className="font-medium text-foreground">{`${hien}/${tong}`}</span>
    </p>
  )
}

export const khop = (text: string, q: string) => text.toLowerCase().includes(q.trim().toLowerCase())

/** Các giá trị khác nhau của một cột, kèm số dòng, cho FilterSelect. */
export function demLuaChon<T>(rows: T[], lay: (r: T) => string, thuTu?: readonly string[]): LuaChon[] {
  const m = new Map<string, number>()
  for (const r of rows) m.set(lay(r), (m.get(lay(r)) ?? 0) + 1)
  return [...m]
    .map(([v, so]) => ({ value: v, label: v, so }))
    .sort((a, b) => (thuTu ? thuTu.indexOf(a.value) - thuTu.indexOf(b.value) : a.label.localeCompare(b.label, "vi")))
}

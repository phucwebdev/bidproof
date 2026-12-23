import { InfoTip } from "@/components/shared/info-tip"

export function PageHeader({
  title,
  info,
  children,
}: {
  title: string
  /** Giải thích thật cần mới có, nằm trong nút "i" cạnh tiêu đề. */
  info?: React.ReactNode
  children?: React.ReactNode
}) {
  return (
    <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-3">
      <div className="flex min-w-0 items-center gap-1">
        <h1 className="font-heading text-[26px] leading-tight font-semibold text-balance">{title}</h1>
        {info && <InfoTip label={title}>{info}</InfoTip>}
      </div>
      {children && <div className="flex flex-wrap gap-2">{children}</div>}
    </div>
  )
}

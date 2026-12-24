import Link from "next/link"

import { PageHeader } from "@/components/shared/page-header"
import { TIM_HIEU, moDuoc } from "@/config/nav"
import { toi } from "@/lib/data"
import { cn } from "@/lib/utils"

/** Tiêu đề và hàng tab chung của bốn trang tìm hiểu. Tab là liên kết nên mỗi trang có địa chỉ riêng. */
export async function TimHieuHeader({ dang, info }: { dang: string; info?: React.ReactNode }) {
  const t = await toi()
  return (
    <div className="flex flex-col gap-4">
      <PageHeader title="Tìm hiểu" info={info} />
      <nav aria-label="Tìm hiểu" className="flex gap-5 overflow-x-auto border-b">
        {TIM_HIEU.filter((x) => moDuoc(x, t)).map((x) => (
          <Link
            key={x.href}
            href={x.href}
            aria-current={x.href === dang ? "page" : undefined}
            className={cn(
              "-mb-px border-b-2 border-transparent py-2.5 text-sm font-medium whitespace-nowrap text-muted-foreground outline-none hover:text-foreground focus-visible:text-primary",
              x.href === dang && "border-primary text-primary",
            )}
          >
            {x.title}
          </Link>
        ))}
      </nav>
    </div>
  )
}

import { SearchXIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty"

export function NoResults({ what, onReset }: { what: string; onReset?: () => void }) {
  return (
    <Empty className="border py-10">
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <SearchXIcon />
        </EmptyMedia>
        <EmptyTitle>Không có {what} nào khớp bộ lọc</EmptyTitle>
        <EmptyDescription>Thử từ khóa khác hoặc bỏ bớt điều kiện lọc.</EmptyDescription>
      </EmptyHeader>
      {onReset && (
        <EmptyContent>
          <Button variant="outline" size="sm" onClick={onReset}>
            Xóa bộ lọc
          </Button>
        </EmptyContent>
      )}
    </Empty>
  )
}

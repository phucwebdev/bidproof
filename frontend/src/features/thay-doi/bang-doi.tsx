import { CircleCheckIcon } from "lucide-react"

import { Person } from "@/components/shared/person"
import { StatusBadge } from "@/components/shared/status-badge"
import { Card, CardAction, CardHeader, CardTitle } from "@/components/ui/card"
import { Empty, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import type { DongDoi, KetLuan } from "@/lib/types"

function O({ kl, lyDo }: { kl: KetLuan; lyDo: string }) {
  return (
    <div className="flex flex-col items-start gap-1.5">
      <StatusBadge value={kl} />
      <span className="text-[13px] text-pretty text-muted-foreground">{lyDo}</span>
    </div>
  )
}

/** Trước và sau một thay đổi, chỉ những chỗ khác đi. */
export function BangDoi({ ten, phu, doi }: { ten: string; phu?: React.ReactNode; doi: DongDoi[] }) {
  return (
    <Card className="min-w-0 gap-0 pb-0">
      <CardHeader>
        <CardTitle>{ten}</CardTitle>
        {phu && <CardAction>{phu}</CardAction>}
      </CardHeader>
      {doi.length === 0 ? (
        <Empty className="py-12">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <CircleCheckIcon className="text-success" />
            </EmptyMedia>
            <EmptyTitle>Không chỗ nào đổi</EmptyTitle>
          </EmptyHeader>
        </Empty>
      ) : (
        <>
        <ul className="divide-y border-t sm:hidden">
          {doi.map((r) => (
            <li key={r.khoa} className="flex flex-col gap-3 px-4 py-3">
              <div className="text-sm font-medium text-pretty">{r.ten}</div>
              <div className="grid grid-cols-[2.75rem_minmax(0,1fr)] gap-x-2 gap-y-3 text-[13px]">
                <span className="text-muted-foreground">Trước</span>
                <O kl={r.truoc} lyDo={r.ly_do_truoc} />
                <span className="text-muted-foreground">Sau</span>
                <O kl={r.sau} lyDo={r.ly_do_sau} />
              </div>
              <div className="text-[13px]">
                <Person name={r.nguoi || "Chưa giao"} />
              </div>
            </li>
          ))}
        </ul>
        <div className="hidden sm:block">
        <Table className="table-fixed">
          <TableHeader>
            <TableRow>
              <TableHead>Chỗ đổi</TableHead>
              <TableHead className="w-[30%]">Trước</TableHead>
              <TableHead className="w-[34%]">Sau</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {doi.map((r) => (
              <TableRow key={r.khoa}>
                <TableCell className="align-top whitespace-normal">
                  <div className="font-medium text-pretty">{r.ten}</div>
                  <div className="mt-1.5 text-[13px]">
                    <Person name={r.nguoi || "Chưa giao"} />
                  </div>
                </TableCell>
                <TableCell className="align-top whitespace-normal">
                  <O kl={r.truoc} lyDo={r.ly_do_truoc} />
                </TableCell>
                <TableCell className="align-top whitespace-normal">
                  <O kl={r.sau} lyDo={r.ly_do_sau} />
                </TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
        </div>
        </>
      )}
    </Card>
  )
}

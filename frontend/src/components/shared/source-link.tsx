import { ExternalLinkIcon } from "lucide-react"

import { Button } from "@/components/ui/button"

export function SourceLink({ href }: { href: string }) {
  if (!href.startsWith("http")) return <span className="text-muted-foreground">{href}</span>
  return (
    <Button variant="ghost" size="icon-sm" asChild>
      <a href={href} target="_blank" rel="noopener noreferrer" aria-label="Mở nguồn trong thẻ mới" title="Nguồn">
        <ExternalLinkIcon />
      </a>
    </Button>
  )
}

import { ExternalLinkIcon } from "lucide-react"

import { Button } from "@/components/ui/button"

export function SourceLink({ href }: { href: string }) {
  if (!href.startsWith("http")) return <span className="text-muted-foreground">{href}</span>
  return (
    <Button variant="link" size="sm" className="h-auto px-0" asChild>
      <a href={href} target="_blank" rel="noopener noreferrer">
        Nguồn
        <ExternalLinkIcon data-icon="inline-end" />
      </a>
    </Button>
  )
}

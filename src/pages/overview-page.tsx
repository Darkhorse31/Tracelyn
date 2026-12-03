import { useEffect, useState } from "react";
import { Link } from "react-router-dom";
import { Plus } from "lucide-react";
import { toast } from "sonner";
import { ServerCard } from "@/components/servers/server-card";
import { HostKeyDialog } from "@/components/servers/host-key-dialog";
import { InfraSummaryCard } from "@/components/infra/summary-card";
import { ServerFormDialog } from "@/components/servers/server-form-dialog";
import { Button, buttonVariants } from "@/components/ui/button";
import { cn } from "@/lib/utils";
import { Skeleton } from "@/components/ui/skeleton";
import { useServersContext } from "@/contexts/servers-context";
import { useOverviewMetrics } from "@/hooks/use-overview-metrics";
import type { ConnectionStatus, ServerRecord } from "@/lib/types";

function statusRank(status: ConnectionStatus | undefined): number {
  switch (status) {
    case "offline":
      return 0;
    case "degraded":
      return 1;
    case "connecting":
      return 2;
    case "disconnected":
      return 3;
    case "connected":
      return 4;
    default:
      return 5;
  }
}

function healthRank(
  status: ConnectionStatus | undefined,
  cpu?: number,
  mem?: number,
): number {
  const base = statusRank(status);
  if (status !== "connected") return base;
  const hot = (cpu ?? 0) > 85 || (mem ?? 0) > 85;
  return hot ? 3.5 : base;
}

function sortServers(
  servers: ServerRecord[],
  statusById: Map<string, { status: ConnectionStatus }>,
  metricsById: Map<string, { cpuPercent: number; memoryPercent: number }>,
) {
  return [...servers].sort((a, b) => {
    const ma = metricsById.get(a.id);
    const mb = metricsById.get(b.id);
    const ra = healthRank(
      statusById.get(a.id)?.status,
      ma?.cpuPercent,
      ma?.memoryPercent,
    );
    const rb = healthRank(
      statusById.get(b.id)?.status,
      mb?.cpuPercent,
      mb?.memoryPercent,
    );
    if (ra !== rb) return ra - rb;
    return a.name.localeCompare(b.name);
  });
}

export function OverviewPage() {
  const { servers, statusById, loading, connect, disconnect, selectedServerId } =
    useServersContext();
  const metricsById = useOverviewMetrics(true);
  const [addOpen, setAddOpen] = useState(false);
  const [busyId, setBusyId] = useState<string | null>(null);
  const [requestedConnection, setRequestedConnection] = useState<string | null>(null);
  const requestedStatus = requestedConnection ? statusById.get(requestedConnection) : undefined;

  useEffect(() => {
    if (requestedStatus?.status === "connected") setRequestedConnection(null);
  }, [requestedStatus]);

  const sorted = sortServers(servers, statusById, metricsById);

  const handleConnect = async (id: string) => {
    setRequestedConnection(null);
    setBusyId(id);
    try {
      const status = await connect(id);
      if (status.status !== "connected") setRequestedConnection(id);
    } catch (err) {
      toast.error("Connection failed", { description: String(err) });
    } finally {
      setBusyId(null);
    }
  };

  const handleDisconnect = async (id: string) => {
    if (requestedConnection === id) setRequestedConnection(null);
    setBusyId(id);
    try {
      await disconnect(id);
    } finally {
      setBusyId(null);
    }
  };

  if (loading) {
    return (
      <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
        {Array.from({ length: 3 }).map((_, i) => (
          <Skeleton key={i} className="h-52 w-full rounded-xl" />
        ))}
      </div>
    );
  }

  if (servers.length === 0) {
    return (
      <div className="flex flex-1 flex-col items-center justify-center gap-4 rounded-xl border border-dashed border-border bg-card/50 px-6 py-16 text-center">
        <h2 className="text-lg font-semibold">No servers configured</h2>
        <p className="max-w-md text-sm text-muted-foreground">
          Add a Linux VPS to verify SSH connectivity and see live CPU, memory,
          disk, and load on this overview.
        </p>
        <Button onClick={() => setAddOpen(true)}>
          <Plus data-icon="inline-start" />
          Add server
        </Button>
        <div className="flex flex-wrap justify-center gap-2">
          <Link to="/how-it-works" className={cn(buttonVariants({ variant: "outline", size: "sm" }))}>
            How Tracelyn works
          </Link>
          <Link to="/setup" className={cn(buttonVariants({ variant: "outline", size: "sm" }))}>
            Setup guide
          </Link>
        </div>
        <ServerFormDialog open={addOpen} onOpenChange={setAddOpen} />
      </div>
    );
  }

  return (
    <div className="flex flex-col gap-4">
      <div className="flex items-center justify-between gap-2">
        <p className="text-sm text-muted-foreground">
          Unhealthy and high-utilization servers are sorted first. Metrics refresh
          about every 2 seconds while connected.
        </p>
        <Button variant="outline" size="sm" onClick={() => setAddOpen(true)}>
          <Plus data-icon="inline-start" />
          Add server
        </Button>
      </div>
      <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
        {sorted.map((server) => (
          <ServerCard
            key={server.id}
            server={server}
            status={statusById.get(server.id)}
            metrics={metricsById.get(server.id)}
            busy={busyId === server.id}
            onConnect={() => handleConnect(server.id)}
            onDisconnect={() => handleDisconnect(server.id)}
          />
        ))}
      </div>
      {selectedServerId && <InfraSummaryCard serverId={selectedServerId} />}
      <ServerFormDialog open={addOpen} onOpenChange={setAddOpen} />
      {requestedConnection && requestedStatus?.hostKey && (
        <HostKeyDialog
          key={`${requestedConnection}:${requestedStatus.hostKey.fingerprint}`}
          challenge={requestedStatus.hostKey}
          onCancel={() => setRequestedConnection(null)}
          onApproved={() => { void handleConnect(requestedConnection); }}
        />
      )}
    </div>
  );
}

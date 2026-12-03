import { useState } from "react";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { approveSshHostKey } from "@/lib/api";
import type { HostKeyChallenge } from "@/lib/types";

interface HostKeyDialogProps {
  challenge: HostKeyChallenge;
  onCancel: () => void;
  onApproved: () => void;
}

export function HostKeyDialog({ challenge, onCancel, onApproved }: HostKeyDialogProps) {
  const [fingerprint, setFingerprint] = useState("");
  const [saving, setSaving] = useState(false);
  const changed = challenge.previousFingerprint !== null;
  const endpoint = challenge.host.includes(":") ? `[${challenge.host}]:${challenge.port}` : `${challenge.host}:${challenge.port}`;

  const approve = async () => {
    setSaving(true);
    try {
      await approveSshHostKey(challenge);
      onApproved();
    } catch (error) {
      toast.error("Could not save SSH host key", { description: String(error) });
    } finally {
      setSaving(false);
    }
  };

  return (
    <Dialog open onOpenChange={(open) => { if (!open && !saving) onCancel(); }}>
      <DialogContent showCloseButton={!saving}>
        <DialogHeader>
          <DialogTitle>{changed ? "SSH host key changed" : "Verify SSH host key"}</DialogTitle>
          <DialogDescription>
            Compare the fingerprint for {endpoint} with the one from your server console or administrator before approving it.
            {changed && " Replace the saved key only after confirming the rotation."}
          </DialogDescription>
        </DialogHeader>
        <dl className="space-y-3">
          {changed && (
            <div>
              <dt className="text-muted-foreground">Saved fingerprint</dt>
              <dd className="break-all font-mono">{challenge.previousFingerprint}</dd>
            </div>
          )}
          <div>
            <dt className="text-muted-foreground">Received fingerprint</dt>
            <dd className="break-all font-mono">{challenge.fingerprint}</dd>
          </div>
        </dl>
        {changed && (
          <div className="space-y-2">
            <Label htmlFor="confirmed-host-fingerprint">Enter the verified replacement fingerprint</Label>
            <Input
              id="confirmed-host-fingerprint"
              value={fingerprint}
              onChange={(event) => setFingerprint(event.target.value)}
              disabled={saving}
              autoComplete="off"
              spellCheck={false}
              className="font-mono"
            />
          </div>
        )}
        <DialogFooter>
          <Button variant="outline" disabled={saving} onClick={onCancel}>Cancel</Button>
          <Button disabled={saving || (changed && fingerprint.trim() !== challenge.fingerprint)} onClick={approve}>
            {saving ? "Verifying…" : changed ? "Replace verified key" : "Trust verified key"}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

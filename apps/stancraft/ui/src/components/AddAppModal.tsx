// File: apps/stancraft/ui/src/components/AddAppModal.tsx

import { useState } from "react";
import { Badge, Button, Input, Modal } from "@stancraft/ui";
import type { AddLocalAppInput, InstallOutcome, ReleaseCheckResult } from "../lib/tauri";

export interface AddAppModalProps {
  open: boolean;
  onClose: () => void;
  onAddLocal: (input: AddLocalAppInput) => Promise<void>;
  onPreviewGitHub: (repo: string) => Promise<ReleaseCheckResult>;
  onInstallGitHub: (args: {
    repo: string;
    name?: string;
    tagline?: string;
  }) => Promise<InstallOutcome>;
  onLaunchInstaller: (path: string) => Promise<void>;
}

export function AddAppModal({
  open,
  onClose,
  onAddLocal,
  onPreviewGitHub,
  onInstallGitHub,
  onLaunchInstaller,
}: AddAppModalProps): JSX.Element | null {
  const [tab, setTab] = useState<"local" | "github">("local");
  const [name, setName] = useState("");
  const [tagline, setTagline] = useState("");
  const [category, setCategory] = useState("Utility");
  const [exePath, setExePath] = useState("");
  const [githubRepo, setGithubRepo] = useState("");
  const [preview, setPreview] = useState<ReleaseCheckResult | null>(null);
  const [installOutcome, setInstallOutcome] = useState<InstallOutcome | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const resetAndClose = (): void => {
    setError(null);
    setPreview(null);
    setInstallOutcome(null);
    onClose();
  };

  const handleLocalSubmit = async (e: React.FormEvent): Promise<void> => {
    e.preventDefault();
    setError(null);
    setBusy(true);
    try {
      await onAddLocal({
        name,
        tagline,
        description: tagline,
        category,
        executable_path: exePath,
        github_repo: githubRepo.trim() ? githubRepo.trim() : null,
        launch_args: [],
      });
      setName("");
      setTagline("");
      setExePath("");
      setGithubRepo("");
      resetAndClose();
    } catch (err) {
      setError(String(err));
    } finally {
      setBusy(false);
    }
  };

  const handlePreview = async (): Promise<void> => {
    setError(null);
    setPreview(null);
    setInstallOutcome(null);
    setBusy(true);
    try {
      const res = await onPreviewGitHub(githubRepo);
      setPreview(res);
    } catch (err) {
      setError(String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleGitHubInstall = async (): Promise<void> => {
    setError(null);
    setBusy(true);
    try {
      const outcome = await onInstallGitHub({
        repo: githubRepo,
        name: name.trim() || undefined,
        tagline: tagline.trim() || undefined,
      });
      setInstallOutcome(outcome);
      if (outcome.asset_kind !== "external_installer") {
        resetAndClose();
      }
    } catch (err) {
      setError(String(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <Modal
      open={open}
      title="Add Application to StanCraft"
      subtitle="Register a local open-source binary or install directly from GitHub Releases."
      onClose={resetAndClose}
    >
      <div className="mb-4 flex gap-1 rounded border border-sc-border bg-sc-bg p-1">
        <button
          type="button"
          onClick={() => {
            setTab("local");
            setError(null);
          }}
          className={`flex-1 rounded py-1.5 text-xs font-medium transition-colors ${
            tab === "local"
              ? "bg-sc-active text-sc-fg"
              : "text-sc-fg-muted hover:text-sc-fg"
          }`}
        >
          Local Executable
        </button>
        <button
          type="button"
          onClick={() => {
            setTab("github");
            setError(null);
          }}
          className={`flex-1 rounded py-1.5 text-xs font-medium transition-colors ${
            tab === "github"
              ? "bg-sc-active text-sc-fg"
              : "text-sc-fg-muted hover:text-sc-fg"
          }`}
        >
          GitHub Release
        </button>
      </div>

      {error ? (
        <div className="mb-3 rounded border border-sc-err/50 bg-sc-bg px-3 py-2 text-xs text-sc-err">
          {error}
        </div>
      ) : null}

      {tab === "local" ? (
        <form onSubmit={handleLocalSubmit} className="space-y-3">
          <div>
            <label className="mb-1 block text-2xs text-sc-fg-secondary">App Name</label>
            <Input
              required
              placeholder="e.g. PhotoCraft"
              value={name}
              onChange={(e) => setName(e.target.value)}
            />
          </div>
          <div>
            <label className="mb-1 block text-2xs text-sc-fg-secondary">Executable Path (.exe)</label>
            <Input
              required
              placeholder="C:\CraftbyAlbert\MyApp\myapp.exe"
              value={exePath}
              onChange={(e) => setExePath(e.target.value)}
            />
          </div>
          <div className="grid grid-cols-2 gap-2">
            <div>
              <label className="mb-1 block text-2xs text-sc-fg-secondary">Tagline</label>
              <Input
                placeholder="Short summary"
                value={tagline}
                onChange={(e) => setTagline(e.target.value)}
              />
            </div>
            <div>
              <label className="mb-1 block text-2xs text-sc-fg-secondary">Category</label>
              <Input
                placeholder="Developer / Creative"
                value={category}
                onChange={(e) => setCategory(e.target.value)}
              />
            </div>
          </div>
          <div>
            <label className="mb-1 block text-2xs text-sc-fg-secondary">
              Optional GitHub Repo (for update checks)
            </label>
            <Input
              placeholder="owner/repository"
              value={githubRepo}
              onChange={(e) => setGithubRepo(e.target.value)}
            />
          </div>
          <div className="flex justify-end gap-2 pt-2">
            <Button variant="ghost" onClick={resetAndClose}>
              Cancel
            </Button>
            <Button variant="primary" type="submit" disabled={busy}>
              {busy ? "Saving..." : "Register App"}
            </Button>
          </div>
        </form>
      ) : (
        <div className="space-y-3">
          <div>
            <label className="mb-1 block text-2xs text-sc-fg-secondary">GitHub Repository</label>
            <div className="flex gap-2">
              <Input
                placeholder="owner/repository"
                value={githubRepo}
                onChange={(e) => setGithubRepo(e.target.value)}
              />
              <Button variant="secondary" disabled={busy || !githubRepo.trim()} onClick={handlePreview}>
                {busy ? "Checking..." : "Inspect"}
              </Button>
            </div>
          </div>

          <div className="grid grid-cols-2 gap-2">
            <div>
              <label className="mb-1 block text-2xs text-sc-fg-secondary">Display Name (optional)</label>
              <Input
                placeholder="Auto from repo"
                value={name}
                onChange={(e) => setName(e.target.value)}
              />
            </div>
            <div>
              <label className="mb-1 block text-2xs text-sc-fg-secondary">Tagline (optional)</label>
              <Input
                placeholder="Short summary"
                value={tagline}
                onChange={(e) => setTagline(e.target.value)}
              />
            </div>
          </div>

          {preview ? (
            <div className="rounded border border-sc-border bg-sc-bg p-3 text-xs">
              <div className="flex items-center justify-between">
                <span className="font-semibold text-sc-fg">{preview.repo}</span>
                <Badge tone="ok">v{preview.latest_version}</Badge>
              </div>
              <div className="mt-1.5 font-mono text-2xs text-sc-fg-secondary">
                Asset: {preview.asset_name ?? "No Windows x64 binary found"}
              </div>
              <div className="mt-1 flex items-center gap-2 text-2xs text-sc-fg-muted">
                <span>Kind: {preview.asset_kind ?? "unsupported"}</span>
                <span>·</span>
                <span>{preview.checksum_url ? "SHA-256 manifest detected" : "Local SHA-256 hash computed"}</span>
              </div>
            </div>
          ) : null}

          {installOutcome && installOutcome.asset_kind === "external_installer" ? (
            <div className="rounded border border-sc-warn/50 bg-sc-bg p-3 text-xs">
              <div className="font-medium text-sc-fg">External Installer Verified</div>
              <div className="mt-1 break-all font-mono text-2xs text-sc-fg-muted">
                SHA-256: {installOutcome.sha256_hex}
              </div>
              <div className="mt-2">
                <Button
                  variant="primary"
                  size="sm"
                  onClick={() => void onLaunchInstaller(installOutcome.executable_path)}
                >
                  Launch External Installer
                </Button>
              </div>
            </div>
          ) : null}

          <div className="flex justify-end gap-2 pt-2">
            <Button variant="ghost" onClick={resetAndClose}>
              Cancel
            </Button>
            <Button
              variant="primary"
              disabled={busy || !preview?.asset_url}
              onClick={handleGitHubInstall}
            >
              {busy ? "Downloading..." : "Download & Install"}
            </Button>
          </div>
        </div>
      )}
    </Modal>
  );
}

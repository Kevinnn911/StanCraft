<!-- File: apps/stancraft/ui/src/components/AddAppModal.svelte -->
<script lang="ts">
  import { Badge, Button, Input, Modal } from "@stancraft/ui";
  import type { AddLocalAppInput, InstallOutcome, ReleaseCheckResult } from "../lib/tauri";

  export interface Props {
    open: boolean;
    onclose: () => void;
    onaddlocal: (input: AddLocalAppInput) => Promise<void>;
    onpreviewgithub: (repo: string) => Promise<ReleaseCheckResult>;
    oninstallgithub: (args: {
      repo: string;
      name?: string;
      tagline?: string;
    }) => Promise<InstallOutcome>;
    onlaunchinstaller: (path: string) => Promise<void>;
  }

  let {
    open,
    onclose,
    onaddlocal,
    onpreviewgithub,
    oninstallgithub,
    onlaunchinstaller,
  }: Props = $props();

  let tab = $state<"local" | "github">("local");
  let name = $state("");
  let tagline = $state("");
  let category = $state("Utility");
  let exePath = $state("");
  let githubRepo = $state("");
  let preview = $state<ReleaseCheckResult | null>(null);
  let installOutcome = $state<InstallOutcome | null>(null);
  let busy = $state(false);
  let error = $state<string | null>(null);

  function resetAndClose(): void {
    error = null;
    preview = null;
    installOutcome = null;
    onclose();
  }

  async function handleLocalSubmit(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    error = null;
    busy = true;
    try {
      await onaddlocal({
        name,
        tagline,
        description: tagline,
        category,
        executable_path: exePath,
        github_repo: githubRepo.trim() ? githubRepo.trim() : null,
        launch_args: [],
      });
      name = "";
      tagline = "";
      exePath = "";
      githubRepo = "";
      resetAndClose();
    } catch (err) {
      error = String(err);
    } finally {
      busy = false;
    }
  }

  async function handlePreview(): Promise<void> {
    error = null;
    preview = null;
    installOutcome = null;
    busy = true;
    try {
      preview = await onpreviewgithub(githubRepo);
    } catch (err) {
      error = String(err);
    } finally {
      busy = false;
    }
  }

  async function handleGitHubInstall(): Promise<void> {
    error = null;
    busy = true;
    try {
      const outcome = await oninstallgithub({
        repo: githubRepo,
        name: name.trim() || undefined,
        tagline: tagline.trim() || undefined,
      });
      installOutcome = outcome;
      if (outcome.asset_kind !== "external_installer") {
        resetAndClose();
      }
    } catch (err) {
      error = String(err);
    } finally {
      busy = false;
    }
  }
</script>

<Modal
  {open}
  title="Add Application to StanCraft"
  subtitle="Register a local open-source binary or install directly from GitHub Releases."
  onclose={resetAndClose}
>
  <div class="mb-4 flex gap-1 rounded border border-sc-border bg-sc-bg p-1">
    <button
      type="button"
      onclick={() => {
        tab = "local";
        error = null;
      }}
      class={`flex-1 rounded py-1.5 text-xs font-medium transition-colors ${
        tab === "local" ? "bg-sc-active text-sc-fg" : "text-sc-fg-muted hover:text-sc-fg"
      }`}
    >
      Local Executable
    </button>
    <button
      type="button"
      onclick={() => {
        tab = "github";
        error = null;
      }}
      class={`flex-1 rounded py-1.5 text-xs font-medium transition-colors ${
        tab === "github" ? "bg-sc-active text-sc-fg" : "text-sc-fg-muted hover:text-sc-fg"
      }`}
    >
      GitHub Release
    </button>
  </div>

  {#if error}
    <div class="mb-3 rounded border border-sc-err/50 bg-sc-bg px-3 py-2 text-xs text-sc-err">
      {error}
    </div>
  {/if}

  {#if tab === "local"}
    <form onsubmit={handleLocalSubmit} class="space-y-3">
      <div>
        <label for="add-app-name" class="mb-1 block text-2xs text-sc-fg-secondary">App Name</label>
        <Input id="add-app-name" required placeholder="e.g. PhotoCraft" bind:value={name} />
      </div>
      <div>
        <label for="add-app-exe" class="mb-1 block text-2xs text-sc-fg-secondary">
          Executable Path (.exe)
        </label>
        <Input
          id="add-app-exe"
          required
          placeholder="C:\CraftbyAlbert\MyApp\myapp.exe"
          bind:value={exePath}
        />
      </div>
      <div class="grid grid-cols-2 gap-2">
        <div>
          <label for="add-app-tagline" class="mb-1 block text-2xs text-sc-fg-secondary">
            Tagline
          </label>
          <Input id="add-app-tagline" placeholder="Short summary" bind:value={tagline} />
        </div>
        <div>
          <label for="add-app-cat" class="mb-1 block text-2xs text-sc-fg-secondary">
            Category
          </label>
          <Input id="add-app-cat" placeholder="Developer / Creative" bind:value={category} />
        </div>
      </div>
      <div>
        <label for="add-app-repo" class="mb-1 block text-2xs text-sc-fg-secondary">
          Optional GitHub Repo (for update checks)
        </label>
        <Input id="add-app-repo" placeholder="owner/repository" bind:value={githubRepo} />
      </div>
      <div class="flex justify-end gap-2 pt-2">
        <Button variant="ghost" onclick={resetAndClose}>Cancel</Button>
        <Button variant="primary" type="submit" disabled={busy}>
          {busy ? "Saving..." : "Register App"}
        </Button>
      </div>
    </form>
  {:else}
    <div class="space-y-3">
      <div>
        <label for="gh-repo" class="mb-1 block text-2xs text-sc-fg-secondary">
          GitHub Repository
        </label>
        <div class="flex gap-2">
          <Input id="gh-repo" placeholder="owner/repository" bind:value={githubRepo} />
          <Button
            variant="secondary"
            disabled={busy || !githubRepo.trim()}
            onclick={handlePreview}
          >
            {busy ? "Checking..." : "Inspect"}
          </Button>
        </div>
      </div>

      <div class="grid grid-cols-2 gap-2">
        <div>
          <label for="gh-name" class="mb-1 block text-2xs text-sc-fg-secondary">
            Display Name (optional)
          </label>
          <Input id="gh-name" placeholder="Auto from repo" bind:value={name} />
        </div>
        <div>
          <label for="gh-tagline" class="mb-1 block text-2xs text-sc-fg-secondary">
            Tagline (optional)
          </label>
          <Input id="gh-tagline" placeholder="Short summary" bind:value={tagline} />
        </div>
      </div>

      {#if preview}
        <div class="rounded border border-sc-border bg-sc-bg p-3 text-xs">
          <div class="flex items-center justify-between">
            <span class="font-semibold text-sc-fg">{preview.repo}</span>
            <Badge tone="ok">v{preview.latest_version}</Badge>
          </div>
          <div class="mt-1.5 font-mono text-2xs text-sc-fg-secondary">
            Asset: {preview.asset_name ?? "No Windows x64 binary found"}
          </div>
          <div class="mt-1 flex items-center gap-2 text-2xs text-sc-fg-muted">
            <span>Kind: {preview.asset_kind ?? "unsupported"}</span>
            <span>·</span>
            <span>
              {preview.checksum_url
                ? "SHA-256 manifest detected"
                : "Local SHA-256 hash computed"}
            </span>
          </div>
        </div>
      {/if}

      {#if installOutcome && installOutcome.asset_kind === "external_installer"}
        <div class="rounded border border-sc-warn/50 bg-sc-bg p-3 text-xs">
          <div class="font-medium text-sc-fg">External Installer Verified</div>
          <div class="mt-1 break-all font-mono text-2xs text-sc-fg-muted">
            SHA-256: {installOutcome.sha256_hex}
          </div>
          <div class="mt-2">
            <Button
              variant="primary"
              size="sm"
              onclick={() =>
                installOutcome && void onlaunchinstaller(installOutcome.executable_path)}
            >
              Launch External Installer
            </Button>
          </div>
        </div>
      {/if}

      <div class="flex justify-end gap-2 pt-2">
        <Button variant="ghost" onclick={resetAndClose}>Cancel</Button>
        <Button
          variant="primary"
          disabled={busy || !preview?.asset_url}
          onclick={handleGitHubInstall}
        >
          {busy ? "Downloading..." : "Download & Install"}
        </Button>
      </div>
    </div>
  {/if}
</Modal>

<script lang="ts">
  import { onMount } from "svelte";
  import type { PadAction } from "$lib/input/gamepad-mapping";
  import type { FriendNetwork } from "$lib/types";

  type Props = {
    network: FriendNetwork;
    connected: boolean;
    onSave: (secret: string) => Promise<void>;
    onForget: () => Promise<void>;
    onOpenPage: (page: "key" | "sign-in" | "token") => void;
    onClose: () => void;
  };

  let { network, connected, onSave, onForget, onOpenPage, onClose }: Props = $props();

  let secret = $state("");
  let busy = $state(false);
  let error = $state<string | null>(null);
  let input = $state<HTMLInputElement>();
  let dialog = $state<HTMLDivElement>();

  /** The controller walks the field and the buttons of the dialog; the key itself is pasted. */
  export const act = (action: PadAction) => {
    const stops = [...(dialog?.querySelectorAll<HTMLElement>("input:not(:disabled), button:not(:disabled)") ?? [])];
    const current = stops.indexOf(document.activeElement as HTMLElement);
    if (action === "confirm") {
      stops[current]?.click();
    } else if (action === "up" || action === "left" || action === "down" || action === "right") {
      const step = action === "down" || action === "right" ? 1 : -1;
      stops[Math.max(0, Math.min(stops.length - 1, current + step))]?.focus();
    }
  };

  const steam = $derived(network === "steam");

  const submit = async (event: SubmitEvent) => {
    event.preventDefault();
    if (busy || secret.trim() === "") {
      return;
    }
    busy = true;
    error = null;
    try {
      await onSave(secret);
    } catch (failure) {
      error = String(failure);
    } finally {
      busy = false;
    }
  };

  const forget = async () => {
    busy = true;
    try {
      await onForget();
    } finally {
      busy = false;
    }
  };

  const handleKeydown = (event: KeyboardEvent) => {
    if (event.key === "Escape") {
      event.preventDefault();
      onClose();
    }
  };

  onMount(() => input?.focus());
</script>

<div class="backdrop" role="presentation" onclick={onClose}></div>
<div class="dialog surface" bind:this={dialog} role="dialog" aria-modal="true" aria-labelledby="connect-title" tabindex="-1" onkeydown={handleKeydown}>
  {#if steam}
    <h2 id="connect-title">Connect Steam friends</h2>
    <ol>
      <li>
        Get a free Web API key from Steam.
        <button type="button" class="link" onclick={() => onOpenPage("key")}>Open the Steam key page</button>
      </li>
      <li>Paste it below. Make sure your friends list is public in your Steam privacy settings.</li>
    </ol>
  {:else}
    <h2 id="connect-title">Connect PlayStation friends</h2>
    <ol>
      <li>
        Sign in to playstation.com in your browser.
        <button type="button" class="link" onclick={() => onOpenPage("sign-in")}>Open playstation.com</button>
      </li>
      <li>
        Then open Sony's token page and copy the <code>npsso</code> value it shows.
        <button type="button" class="link" onclick={() => onOpenPage("token")}>Open the token page</button>
      </li>
      <li>Paste it below. Lounge uses it once to sign in, then only reads your friends list.</li>
    </ol>
  {/if}

  <form onsubmit={submit}>
    <label for="connect-secret">{steam ? "Steam Web API key" : "NPSSO token"}</label>
    <input
      id="connect-secret"
      bind:this={input}
      bind:value={secret}
      type="password"
      autocomplete="off"
      spellcheck="false"
      placeholder={steam ? "32 characters" : "64 characters"}
      aria-describedby="connect-note"
      disabled={busy}
    />
    <p id="connect-note" class="note">
      {#if steam}
        Lounge keeps this key in Windows Credential Manager, never in a file.
      {:else}
        Lounge swaps it for a sign-in that lasts about two months and keeps that in Windows Credential Manager, never in a file.
        This uses PlayStation's unofficial app API, which Sony may change at any time.
      {/if}
    </p>
    {#if error}
      <p class="error" role="alert">{error}</p>
    {/if}
    <div class="buttons">
      <button type="submit" class="btn" disabled={busy || secret.trim() === ""}>{busy ? "Checking…" : steam ? "Save" : "Connect"}</button>
      <button type="button" class="btn" onclick={onClose}>Cancel</button>
      {#if connected}
        <button type="button" class="btn" onclick={forget} disabled={busy}>Disconnect</button>
      {/if}
    </div>
  </form>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 30;
    background: rgba(10, 10, 12, 0.6);
  }

  .dialog {
    position: fixed;
    z-index: 31;
    left: 50%;
    top: 50%;
    width: min(5.952rem, calc(100vw - 0.3286rem));
    max-height: calc(100vh - 0.3286rem);
    overflow-y: auto;
    padding: 0.2852rem;
    transform: translate(-50%, -50%);
    user-select: text;
  }

  h2 {
    margin: 0 0 0.1426rem;
    font-size: 0.2232rem;
    font-weight: 700;
  }

  ol {
    margin: 0 0 0.2046rem;
    padding-left: 0.2046rem;
    display: flex;
    flex-direction: column;
    gap: 0.1054rem;
    font-size: 0.155rem;
    line-height: 1.45;
    color: var(--text-secondary);
  }

  code {
    padding: 0.01rem 0.0496rem;
    border-radius: 0.0496rem;
    background: rgba(255, 255, 255, 0.1);
    font-size: 0.1426rem;
  }

  .link {
    display: block;
    margin-top: 0.0434rem;
    padding: 0;
    border: 0;
    background: none;
    color: var(--text);
    font-size: 0.155rem;
    font-weight: 600;
    text-decoration: underline;
    cursor: pointer;
  }

  form {
    display: flex;
    flex-direction: column;
    gap: 0.0806rem;
  }

  label {
    font-size: 0.1426rem;
    font-weight: 600;
  }

  input {
    height: 0.4898rem;
    padding: 0 0.1426rem;
    border-radius: 0.124rem;
    border: 0.01rem solid rgba(255, 255, 255, 0.2);
    background: #0a0a0c;
    color: var(--text);
    font: inherit;
    font-size: 0.155rem;
  }

  input:focus {
    outline: 0.0186rem solid var(--text);
    outline-offset: 0.0186rem;
  }

  .note {
    margin: 0;
    font-size: 0.1426rem;
    line-height: 1.4;
    color: var(--text-tertiary);
  }

  .error {
    margin: 0.0434rem 0 0;
    font-size: 0.1426rem;
    color: #ff8a80;
  }

  .buttons {
    display: flex;
    gap: 0.1054rem;
    margin-top: 0.124rem;
  }

  .buttons .btn {
    height: 0.4464rem;
    font-size: 0.155rem;
  }

  .buttons .btn:focus {
    outline: none;
    background: #fff;
    color: var(--bg);
  }

  .link:focus {
    outline: 0.0186rem solid #fff;
    outline-offset: 0.0372rem;
  }

  button:disabled {
    opacity: 0.5;
    cursor: default;
  }
</style>

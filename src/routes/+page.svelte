<script lang="ts">
  import { onMount } from "svelte";
  import { fade, fly, scale } from "svelte/transition";
  import { backOut, cubicOut } from "svelte/easing";
  import { SvelteSet } from "svelte/reactivity";
  import { listen } from "@tauri-apps/api/event";
  import { open as openDialog } from "@tauri-apps/plugin-dialog";

  import { api, isMac, type Library, type Playlist, type Progress, type Summary, type User } from "$lib/api";
  import { i18n, type Lang } from "$lib/i18n.svelte";
  import Login from "$lib/components/Login.svelte";
  import Logo from "$lib/components/Logo.svelte";
  import Segmented from "$lib/components/Segmented.svelte";
  import PlaylistCard from "$lib/components/PlaylistCard.svelte";
  import PlaylistRow from "$lib/components/PlaylistRow.svelte";
  import FilterMenu from "$lib/components/FilterMenu.svelte";
  import SortMenu from "$lib/components/SortMenu.svelte";
  import { filters } from "$lib/filters.svelte";
  import DownloadSheet from "$lib/components/DownloadSheet.svelte";
  import Spinner from "$lib/components/Spinner.svelte";
  import Toasts, { toast } from "$lib/components/Toasts.svelte";

  type Tab = "mine" | "profile" | "links";
  type View = { lib: Library | null; loading: boolean; error: string | null; input: string };

  let phase = $state<"boot" | "login" | "main">("boot");
  let user = $state<User | null>(null);
  let tab = $state<Tab>("mine");
  let views = $state<Record<Tab, View>>({
    mine: { lib: null, loading: false, error: null, input: "" },
    profile: { lib: null, loading: false, error: null, input: "" },
    links: { lib: null, loading: false, error: null, input: "" },
  });
  let view = $derived(views[tab]);

  let checking = $state(false);
  let query = $state("");
  const selected = new SvelteSet<string>();
  let lastClicked = -1;

  let folder = $state(localStorage.getItem("folder") ?? "");
  let layout = $state<"grid" | "list">(localStorage.getItem("layout") === "list" ? "list" : "grid");
  let visBusy = $state<"public" | "private" | null>(null);
  let menuOpen = $state(false);
  let ambient = $state<string | null>(null);

  // download sheet
  let sheetItems = $state<Playlist[] | null>(null);
  let progress = $state<Record<string, Progress>>({});
  let summary = $state<Summary | null>(null);

  let visible = $derived(filters.apply(view.lib?.playlists ?? [], { ownership: tab !== "links", query }));
  let total = $derived(view.lib?.playlists.length ?? 0);
  let chosen = $derived(visible.filter((p) => selected.has(p.id)));
  /** Selected playlists the signed-in user owns: the only ones Spotify lets us edit. */
  let editable = $derived(chosen.filter((p) => p.ownerId === user?.id));
  let counts = $derived.by(() => {
    const list = view.lib?.playlists ?? [];
    return { owned: list.filter((p) => p.owned).length, followed: list.filter((p) => !p.owned).length };
  });

  onMount(() => {
    document.documentElement.lang = i18n.lang === "pt" ? "pt-BR" : "en";
    const unlisten = listen<Progress>("cover-progress", (e) => {
      progress[e.payload.id] = e.payload;
    });
    (async () => {
      if (!folder) folder = await api.defaultFolder();
      try {
        const u = await api.session();
        if (u) enter(u);
        else phase = "login";
      } catch (e) {
        toast(i18n.error(e));
        phase = "login";
      }
    })();
    return () => {
      unlisten.then((f) => f());
    };
  });

  function enter(u: User) {
    user = u;
    phase = "main";
    if (!views.mine.lib) loadMine();
  }

  async function signOut() {
    menuOpen = false;
    await api.logout();
    user = null;
    for (const k of Object.keys(views) as Tab[]) views[k] = { lib: null, loading: false, error: null, input: "" };
    selected.clear();
    tabValue = "mine";
    phase = "login";
  }

  /** Shared loader: handles spinners, errors and session expiry. */
  async function load(t: Tab, fn: () => Promise<Library>) {
    const v = views[t];
    v.loading = true;
    v.error = null;
    try {
      const lib = await fn();
      v.lib = lib;
      selected.clear();
      lastClicked = -1;
    } catch (e) {
      if ((e as { code?: string })?.code === "NOT_LOGGED_IN") {
        toast(i18n.error(e));
        signOut();
        return;
      }
      v.error = i18n.error(e);
    } finally {
      v.loading = false;
    }
  }

  async function loadMine() {
    await load("mine", api.myPlaylists);
    verifyVisibility();
  }

  /** /me/playlists can misreport `public`; read the real flag for the user's own playlists. */
  async function verifyVisibility() {
    const lib = views.mine.lib;
    if (!lib || !user) return;
    const own = lib.playlists.filter((p) => p.ownerId === user!.id);
    if (!own.length) return;
    checking = true;
    try {
      const real = new Map((await api.checkVisibility(own.map((p) => p.id))).map((r) => [r.id, r.public]));
      for (const p of own) {
        const v = real.get(p.id);
        if (v != null) p.public = v;
      }
    } catch (e) {
      if ((e as { code?: string })?.code === "NOT_LOGGED_IN") signOut();
    } finally {
      checking = false;
    }
  }

  function searchProfile(e?: Event) {
    e?.preventDefault();
    const input = views.profile.input.trim();
    if (input) load("profile", () => api.userPlaylists(input));
  }

  function loadLinks() {
    const inputs = views.links.input.split(/[\s,]+/).filter(Boolean);
    if (!inputs.length) return;
    load("links", async () => {
      const r = await api.fromLinks(inputs);
      if (r.failed.length) toast(i18n.t.linksFailed(r.failed.length), "info");
      return { userId: "", displayName: "", playlists: r.playlists };
    });
  }

  function toggle(p: Playlist, index: number, e: MouseEvent) {
    if (e.shiftKey && lastClicked >= 0) {
      const [a, b] = [Math.min(lastClicked, index), Math.max(lastClicked, index)];
      const on = !selected.has(p.id);
      for (const item of visible.slice(a, b + 1)) on ? selected.add(item.id) : selected.delete(item.id);
    } else {
      selected.has(p.id) ? selected.delete(p.id) : selected.add(p.id);
    }
    lastClicked = index;
  }

  function selectAll() {
    const all = visible.every((p) => selected.has(p.id));
    for (const p of visible) all ? selected.delete(p.id) : selected.add(p.id);
  }

  async function pickFolder() {
    const dir = await openDialog({ directory: true, defaultPath: folder || undefined });
    if (typeof dir === "string") {
      folder = dir;
      localStorage.setItem("folder", dir);
    }
  }

  async function download() {
    const items = chosen.slice();
    if (!items.length) return;
    const owner = view.lib?.displayName ?? "";
    progress = {};
    summary = null;
    sheetItems = items;
    try {
      summary = await api.download(
        items.map((p) => ({ id: p.id, name: p.name, user: tab === "links" ? p.ownerName : owner || p.ownerName, images: p.images })),
        folder,
      );
    } catch (e) {
      toast(i18n.error(e));
      summary = { saved: 0, failed: items.length, cancelled: false, folder };
    }
  }

  function setLayout(l: "grid" | "list") {
    layout = l;
    localStorage.setItem("layout", l);
  }

  async function setVisibility(pub: boolean) {
    const targets = editable.slice();
    const skipped = chosen.length - targets.length;
    if (!targets.length) {
      toast(i18n.t.visNoneOwned, "info");
      return;
    }
    visBusy = pub ? "public" : "private";
    const ids = targets.map((p) => p.id);
    try {
      let results;
      try {
        results = await api.setVisibility(ids, pub);
      } catch (e) {
        if ((e as { code?: string })?.code !== "NEED_REAUTH") throw e;
        // Older session without edit scopes: re-authorize, then retry once.
        toast(i18n.t.needReauth, "info");
        user = await api.login();
        results = await api.setVisibility(ids, pub);
      }
      // Show what Spotify actually reports, not what we asked for.
      const actual = new Map(results.filter((r) => r.actual != null).map((r) => [r.id, r.actual as boolean]));
      for (const v of Object.values(views))
        for (const p of v.lib?.playlists ?? []) if (actual.has(p.id)) p.public = actual.get(p.id)!;
      const ok = results.filter((r) => r.ok).length;
      const notApplied = results.filter((r) => r.error === "NOT_APPLIED").length;
      const failed = results.length - ok - notApplied;
      if (ok) toast(i18n.t.visDone(ok, pub), "info");
      if (notApplied) toast(i18n.t.visNotApplied(notApplied));
      if (failed) toast(i18n.t.visFailed(failed));
      if (skipped) toast(i18n.t.visSkipped(skipped), "info");
      if (ok && pub) toast(i18n.t.visProfileHint, "info");
    } catch (e) {
      const code = (e as { code?: string })?.code;
      if (code === "NOT_LOGGED_IN") {
        toast(i18n.error(e));
        signOut();
      } else if (code !== "CANCELLED") {
        toast(i18n.error(e));
      }
    } finally {
      visBusy = null;
    }
  }

  function closeSheet() {
    sheetItems = null;
    if (summary && !summary.cancelled && summary.failed === 0) selected.clear();
  }

  function switchTab(t: Tab) {
    tab = t;
    query = "";
    lastClicked = -1;
  }

  const langs: { value: Lang; label: string }[] = [
    { value: "pt", label: "PT" },
    { value: "en", label: "EN" },
  ];
  let lang = $state<Lang>(i18n.lang);
  $effect(() => {
    if (lang !== i18n.lang) i18n.set(lang);
  });

  let tabs = $derived([
    { value: "mine" as Tab, label: i18n.t.tabMine },
    { value: "profile" as Tab, label: i18n.t.tabProfile },
    { value: "links" as Tab, label: i18n.t.tabLinks },
  ]);
  let tabValue = $state<Tab>("mine");
  $effect(() => {
    if (tabValue !== tab) switchTab(tabValue);
  });

  function onkey(e: KeyboardEvent) {
    if (phase !== "main" || sheetItems) return;
    const typing = (e.target as HTMLElement)?.closest("input, textarea");
    if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "a" && !typing) {
      e.preventDefault();
      selectAll();
    }
    if (e.key === "Escape") menuOpen = false;
  }
</script>

<svelte:window onkeydown={onkey} />

{#snippet arrow(key: string)}
  <svg class="lh-arrow" class:show={filters.sortKey === key} class:flip={filters.sortDir === "desc"} width="10" height="10" viewBox="0 0 24 24"
    ><path d="M12 19V5m0 0-6 6m6-6 6 6" stroke="currentColor" stroke-width="3" fill="none" stroke-linecap="round" stroke-linejoin="round" /></svg
  >
{/snippet}

<div class="app" class:mac={isMac}>
  <!-- Ambient background: slow aurora + the hovered cover, blurred -->
  <div class="ambient" aria-hidden="true">
    <div class="blob a"></div>
    <div class="blob b"></div>
    <div class="blob c"></div>
    {#key ambient}
      {#if ambient}
        <img class="ambient-img" src={ambient} alt="" transition:fade={{ duration: 700 }} />
      {/if}
    {/key}
    <div class="grain"></div>
  </div>

  {#if isMac}<div class="drag-strip" data-tauri-drag-region></div>{/if}

  {#if phase === "boot"}
    <div class="boot" out:fade={{ duration: 200 }}>
      <div in:scale={{ start: 0.8, duration: 600, easing: backOut }}><Logo size={72} /></div>
    </div>
  {:else if phase === "login"}
    <div class="screen" in:fade={{ duration: 400, delay: 150 }} out:fade={{ duration: 200 }}>
      <div class="corner-lang"><Segmented options={langs} bind:value={lang} size="sm" /></div>
      <Login onlogin={enter} onerror={(m) => toast(m)} />
    </div>
  {:else}
    <div class="screen main" in:fade={{ duration: 450, delay: 150 }}>
      <header class="topbar" data-tauri-drag-region in:fly={{ y: -16, duration: 600, delay: 150, easing: cubicOut }}>
        <div class="brand" data-tauri-drag-region>
          <Logo size={26} />
          <span data-tauri-drag-region>Spotiscraper</span>
        </div>
        <div class="tabs"><Segmented options={tabs} bind:value={tabValue} /></div>
        <div class="right">
          <Segmented options={langs} bind:value={lang} size="sm" />
          <div class="user">
            <button class="avatar-btn" onclick={() => (menuOpen = !menuOpen)} aria-haspopup="menu" aria-expanded={menuOpen}>
              {#if user?.avatar}
                <img src={user.avatar} alt="" />
              {:else}
                <span class="initial">{user?.displayName?.[0]?.toUpperCase() ?? "?"}</span>
              {/if}
            </button>
            {#if menuOpen}
              <button class="menu-catcher" aria-label={i18n.t.close} onclick={() => (menuOpen = false)}></button>
              <div class="menu glass" role="menu" transition:scale={{ start: 0.92, duration: 220, easing: cubicOut }}>
                <div class="menu-user">
                  <div class="menu-name">{user?.displayName}</div>
                  <div class="menu-id">{user?.id}</div>
                </div>
                <button class="menu-item" role="menuitem" onclick={signOut}>
                  <svg width="15" height="15" viewBox="0 0 24 24"
                    ><path d="M15 4h3a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2h-3M10 17l-5-5 5-5M5 12h11" stroke="currentColor" stroke-width="2" fill="none" stroke-linecap="round" stroke-linejoin="round" /></svg
                  >
                  {i18n.t.signOut}
                </button>
              </div>
            {/if}
          </div>
        </div>
      </header>

      <main class="content">
        {#key tab}
          <div class="pane" in:fly={{ y: 10, duration: 450, easing: cubicOut }}>
            <!-- source input -->
            {#if tab === "profile"}
              <form class="source" onsubmit={searchProfile}>
                <p class="intro">{i18n.t.profileIntro}</p>
                <div class="source-row">
                  <div class="input-wrap">
                    <svg class="input-icon" width="16" height="16" viewBox="0 0 24 24"
                      ><path d="M20 21v-1.5a4.5 4.5 0 0 0-4.5-4.5h-7A4.5 4.5 0 0 0 4 19.5V21M12 11a4 4 0 1 0 0-8 4 4 0 0 0 0 8" stroke="currentColor" stroke-width="2" fill="none" stroke-linecap="round" /></svg
                    >
                    <input class="field with-icon" placeholder={i18n.t.profilePlaceholder} bind:value={views.profile.input} spellcheck="false" />
                  </div>
                  <button class="btn primary" type="submit" disabled={!views.profile.input.trim() || view.loading}>
                    {#if view.loading}<Spinner size={14} />{/if}
                    {i18n.t.search}
                  </button>
                </div>
              </form>
            {:else if tab === "links"}
              <div class="source">
                <p class="intro">{i18n.t.linksIntro}</p>
                <div class="source-row top">
                  <textarea class="field" rows="3" placeholder={i18n.t.linksPlaceholder} bind:value={views.links.input} spellcheck="false"></textarea>
                  <button class="btn primary" onclick={loadLinks} disabled={!views.links.input.trim() || view.loading}>
                    {#if view.loading}<Spinner size={14} />{/if}
                    {i18n.t.load}
                  </button>
                </div>
              </div>
            {/if}

            <!-- results -->
            {#if view.loading && !view.lib}
              <div class="grid">
                {#each Array(12) as _, i}
                  <div class="skeleton" style="--d:{i * 40}ms">
                    <div class="sk-cover"></div>
                    <div class="sk-line"></div>
                    <div class="sk-line short"></div>
                  </div>
                {/each}
              </div>
            {:else if view.error}
              <div class="state" in:scale={{ start: 0.95, duration: 400, easing: backOut }}>
                <div class="state-icon err">!</div>
                <p>{view.error}</p>
                {#if tab === "mine"}<button class="btn" onclick={loadMine}>{i18n.t.retry}</button>{/if}
                {#if tab === "profile" && views.profile.error === i18n.t.errors.PROFILE_UNAVAILABLE}
                  <button class="btn" onclick={() => (tabValue = "links")}>{i18n.t.tabLinks} →</button>
                {/if}
              </div>
            {:else if view.lib}
              <div class="toolbar">
                <div class="title">
                  <h1>{tab === "links" ? i18n.t.tabLinks : view.lib.displayName}</h1>
                  <span class="count">
                    {visible.length === total ? i18n.t.playlists(total) : i18n.t.showing(visible.length, total)}
                  </span>
                  {#if checking && tab === "mine"}
                    <span class="checking" transition:fade><Spinner size={12} /> {i18n.t.checkingVis}</span>
                  {/if}
                </div>
                <div class="filters">
                  {#if tab !== "links"}
                    <button class="chip" class:on={filters.owned} onclick={() => (filters.owned = !filters.owned)}>
                      <span class="chip-dot"></span>{i18n.t.filterOwned}<em>{counts.owned}</em>
                    </button>
                    <button class="chip" class:on={filters.followed} onclick={() => (filters.followed = !filters.followed)}>
                      <span class="chip-dot"></span>{i18n.t.filterFollowed}<em>{counts.followed}</em>
                    </button>
                  {/if}
                  <div class="search">
                    <svg width="14" height="14" viewBox="0 0 24 24"
                      ><path d="m20 20-4.5-4.5M17 10.5a6.5 6.5 0 1 1-13 0 6.5 6.5 0 0 1 13 0Z" stroke="currentColor" stroke-width="2.2" fill="none" stroke-linecap="round" /></svg
                    >
                    <input placeholder={i18n.t.filterName} bind:value={query} spellcheck="false" />
                  </div>
                  <FilterMenu showVisibility={tab === "mine"} />
                  <SortMenu showVisibility={tab === "mine"} />
                  <button class="btn ghost small" onclick={selectAll} disabled={!visible.length}>
                    {visible.length && visible.every((p) => selected.has(p.id)) ? i18n.t.selectNone : i18n.t.selectAll}
                  </button>
                  <div class="view-toggle" role="radiogroup">
                    <span class="vt-pill" class:right={layout === "list"}></span>
                    <button role="radio" aria-checked={layout === "grid"} class:on={layout === "grid"} title={i18n.t.viewGrid} onclick={() => setLayout("grid")}>
                      <svg width="15" height="15" viewBox="0 0 24 24"
                        ><path d="M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z" stroke="currentColor" stroke-width="2" fill="none" stroke-linejoin="round" /></svg
                      >
                    </button>
                    <button role="radio" aria-checked={layout === "list"} class:on={layout === "list"} title={i18n.t.viewList} onclick={() => setLayout("list")}>
                      <svg width="15" height="15" viewBox="0 0 24 24"
                        ><path d="M9 6h11M9 12h11M9 18h11M4.5 6h.01M4.5 12h.01M4.5 18h.01" stroke="currentColor" stroke-width="2.4" fill="none" stroke-linecap="round" /></svg
                      >
                    </button>
                  </div>
                </div>
              </div>

              {#if visible.length}
                {#key layout}
                  {#if layout === "grid"}
                    <div class="grid" class:dim={view.loading} in:fade={{ duration: 250 }}>
                      {#each visible as p, i (p.id)}
                        <PlaylistCard
                          playlist={p}
                          index={i}
                          selected={selected.has(p.id)}
                          ontoggle={(e) => toggle(p, i, e)}
                          onhover={(u) => (ambient = u)}
                        />
                      {/each}
                    </div>
                  {:else}
                    <div class="list" class:dim={view.loading} in:fade={{ duration: 250 }}>
                      <div class="list-head">
                        <span class="lh-spacer"></span>
                        <button class="lh lh-name" class:on={filters.sortKey === "name"} onclick={() => filters.sortBy("name")}>
                          {i18n.t.colName}{@render arrow("name")}
                        </button>
                        {#if tab === "mine"}
                          <button class="lh lh-vis" class:on={filters.sortKey === "visibility"} onclick={() => filters.sortBy("visibility")}>
                            {i18n.t.colVisibility}{@render arrow("visibility")}
                          </button>
                        {/if}
                        <button class="lh lh-tracks" class:on={filters.sortKey === "tracks"} onclick={() => filters.sortBy("tracks")}>
                          {i18n.t.colTracks}{@render arrow("tracks")}
                        </button>
                      </div>
                      {#each visible as p, i (p.id)}
                        <PlaylistRow
                          playlist={p}
                          index={i}
                          mine={p.ownerId === user?.id}
                          selected={selected.has(p.id)}
                          ontoggle={(e) => toggle(p, i, e)}
                          onhover={(u) => (ambient = u)}
                        />
                      {/each}
                    </div>
                  {/if}
                {/key}
              {:else}
                <div class="state" in:fade>
                  <div class="state-icon">∅</div>
                  <p class="state-title">{i18n.t.emptyTitle}</p>
                  <p>{view.lib.playlists.length ? i18n.t.emptyFilter : i18n.t.emptyMine}</p>
                </div>
              {/if}
            {/if}
          </div>
        {/key}
      </main>

      {#if chosen.length}
        <div class="dock-wrap">
          <div class="dock glass" transition:fly={{ y: 80, duration: 550, easing: backOut }}>
            <div class="dock-count">
              {#key chosen.length}<span class="num" in:fly={{ y: -8, duration: 300 }}>{chosen.length}</span>{/key}
              <span class="lbl">{i18n.t.selected(chosen.length).replace(/^\d+\s/, "")}</span>
            </div>
            <div class="divider"></div>
            {#if editable.length}
              <div class="vis-group" transition:scale={{ start: 0.8, duration: 300, easing: backOut }}>
                <small>{i18n.t.visibility}</small>
                <div class="vis-buttons">
                  <button class="vis-btn" onclick={() => setVisibility(true)} disabled={visBusy !== null} title={i18n.t.makePublic}>
                    {#if visBusy === "public"}<Spinner size={13} />{:else}<svg width="14" height="14" viewBox="0 0 24 24"
                        ><circle cx="12" cy="12" r="9" stroke="currentColor" stroke-width="2" fill="none" /><path d="M3 12h18M12 3c2.5 2.6 3.8 5.6 3.8 9s-1.3 6.4-3.8 9c-2.5-2.6-3.8-5.6-3.8-9S9.5 5.6 12 3" stroke="currentColor" stroke-width="1.8" fill="none" /></svg
                      >{/if}
                    {i18n.t.makePublic}
                  </button>
                  <button class="vis-btn" onclick={() => setVisibility(false)} disabled={visBusy !== null} title={i18n.t.makePrivate}>
                    {#if visBusy === "private"}<Spinner size={13} />{:else}<svg width="14" height="14" viewBox="0 0 24 24"
                        ><path d="M7 10V7a5 5 0 0 1 10 0v3M5.5 10h13a1.5 1.5 0 0 1 1.5 1.5v8a1.5 1.5 0 0 1-1.5 1.5h-13A1.5 1.5 0 0 1 4 19.5v-8A1.5 1.5 0 0 1 5.5 10Z" stroke="currentColor" stroke-width="2" fill="none" /></svg
                      >{/if}
                    {i18n.t.makePrivate}
                  </button>
                </div>
              </div>
              <div class="divider"></div>
            {/if}
            <button class="dock-folder" onclick={pickFolder} title={folder}>
              <svg width="16" height="16" viewBox="0 0 24 24"
                ><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z" stroke="currentColor" stroke-width="2" fill="none" stroke-linejoin="round" /></svg
              >
              <span class="folder-text"><small>{i18n.t.folder}</small><span class="folder-path">{folder}</span></span>
              <span class="change">{i18n.t.change}</span>
            </button>
            <button class="btn primary" onclick={download}>
              <svg width="16" height="16" viewBox="0 0 24 24"
                ><path d="M12 4v11m0 0-4.5-4.5M12 15l4.5-4.5M5 20h14" stroke="currentColor" stroke-width="2.4" fill="none" stroke-linecap="round" stroke-linejoin="round" /></svg
              >
              {i18n.t.download}
            </button>
          </div>
        </div>
      {/if}
    </div>
  {/if}

  {#if sheetItems}
    <DownloadSheet items={sheetItems} {progress} {summary} {folder} onclose={closeSheet} />
  {/if}

  <Toasts />
</div>

<style>
  .app {
    position: relative;
    height: 100vh;
    overflow: hidden;
    isolation: isolate;
  }

  /* ---------- ambient ---------- */
  .ambient {
    position: absolute;
    inset: 0;
    z-index: -1;
    overflow: hidden;
    background: radial-gradient(1200px 700px at 50% -20%, #14161b 0%, var(--bg) 60%);
  }
  .blob {
    position: absolute;
    width: 620px;
    height: 620px;
    border-radius: 50%;
    filter: blur(110px);
    opacity: 0.16;
    will-change: transform;
  }
  .blob.a {
    background: #3ee08f;
    top: -260px;
    left: -160px;
    animation: drift-a 26s ease-in-out infinite alternate;
  }
  .blob.b {
    background: #2bd2ff;
    bottom: -320px;
    right: -200px;
    opacity: 0.12;
    animation: drift-b 32s ease-in-out infinite alternate;
  }
  .blob.c {
    background: #8a5cff;
    top: 40%;
    left: 45%;
    width: 420px;
    height: 420px;
    opacity: 0.07;
    animation: drift-c 22s ease-in-out infinite alternate;
  }
  .ambient-img {
    position: absolute;
    inset: -20%;
    width: 140%;
    height: 140%;
    object-fit: cover;
    filter: blur(90px) saturate(1.6);
    opacity: 0.22;
  }
  .grain {
    position: absolute;
    inset: 0;
    opacity: 0.035;
    background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='160' height='160'%3E%3Cfilter id='n'%3E%3CfeTurbulence baseFrequency='.9' numOctaves='2'/%3E%3C/filter%3E%3Crect width='100%25' height='100%25' filter='url(%23n)'/%3E%3C/svg%3E");
  }
  @keyframes drift-a {
    to {
      transform: translate(220px, 140px) scale(1.15);
    }
  }
  @keyframes drift-b {
    to {
      transform: translate(-260px, -120px) scale(1.1);
    }
  }
  @keyframes drift-c {
    to {
      transform: translate(-200px, 120px) scale(1.3);
    }
  }

  .drag-strip {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    height: 28px;
    z-index: 40;
  }

  .boot {
    height: 100%;
    display: grid;
    place-items: center;
  }
  .screen {
    position: absolute;
    inset: 0;
  }
  .corner-lang {
    position: absolute;
    top: 16px;
    right: 18px;
    z-index: 2;
  }
  .mac .corner-lang {
    top: 34px;
  }

  /* ---------- top bar ---------- */
  .main {
    display: flex;
    flex-direction: column;
  }
  .topbar {
    position: relative;
    z-index: 30;
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    gap: 16px;
    padding: 14px 20px;
    border-bottom: 1px solid var(--border);
    background: rgba(12, 12, 16, 0.55);
    backdrop-filter: blur(24px) saturate(160%);
    -webkit-backdrop-filter: blur(24px) saturate(160%);
  }
  .mac .topbar {
    padding-top: 30px;
    padding-left: 88px;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    font-weight: 700;
    letter-spacing: -0.01em;
    font-size: 15px;
  }
  .right {
    display: flex;
    justify-content: flex-end;
    align-items: center;
    gap: 12px;
  }
  .user {
    position: relative;
  }
  .avatar-btn {
    width: 32px;
    height: 32px;
    border-radius: 50%;
    overflow: hidden;
    display: grid;
    place-items: center;
    background: linear-gradient(135deg, var(--accent), var(--accent-2));
    box-shadow: 0 0 0 2px rgba(255, 255, 255, 0.1);
    transition:
      transform 0.4s var(--spring),
      box-shadow 0.2s;
  }
  .avatar-btn:hover {
    transform: scale(1.08);
    box-shadow: 0 0 0 2px rgba(255, 255, 255, 0.25);
  }
  .avatar-btn img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .initial {
    font-weight: 700;
    color: var(--accent-ink);
  }
  .menu-catcher {
    position: fixed;
    inset: 0;
    z-index: 1;
    cursor: default;
  }
  .menu {
    position: absolute;
    right: 0;
    top: 42px;
    z-index: 2;
    min-width: 220px;
    padding: 6px;
    border-radius: 14px;
    transform-origin: top right;
    background: rgba(30, 30, 38, 0.86);
  }
  .menu-user {
    padding: 10px 12px;
    border-bottom: 1px solid var(--border);
    margin-bottom: 4px;
  }
  .menu-name {
    font-weight: 600;
  }
  .menu-id {
    color: var(--faint);
    font-size: 12px;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .menu-item {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 12px;
    border-radius: 8px;
    text-align: left;
    color: var(--muted);
    transition:
      background 0.15s,
      color 0.15s;
  }
  .menu-item:hover {
    background: var(--danger);
    color: #fff;
  }

  /* ---------- content ---------- */
  .content {
    flex: 1;
    overflow-y: auto;
    overflow-x: hidden;
    scroll-behavior: smooth;
  }
  .pane {
    padding: 24px 28px 140px;
    max-width: 1400px;
    margin: 0 auto;
  }
  .source {
    margin-bottom: 26px;
    padding: 18px;
    border-radius: var(--radius-lg);
    background: var(--surface);
    border: 1px solid var(--border);
  }
  .intro {
    color: var(--muted);
    font-size: 13px;
    margin-bottom: 12px;
  }
  .source-row {
    display: flex;
    gap: 10px;
    align-items: center;
  }
  .source-row.top {
    align-items: stretch;
  }
  .source-row .btn {
    height: 40px;
  }
  .source-row.top .btn {
    height: auto;
    min-width: 110px;
  }
  .input-wrap {
    position: relative;
    flex: 1;
  }
  .input-icon {
    position: absolute;
    left: 13px;
    top: 50%;
    transform: translateY(-50%);
    color: var(--faint);
    pointer-events: none;
  }
  .field.with-icon {
    padding-left: 38px;
  }

  .toolbar {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 14px 20px;
    margin-bottom: 14px;
    padding: 0 10px;
  }
  .title {
    display: flex;
    align-items: baseline;
    gap: 12px;
    min-width: 0;
  }
  h1 {
    font-size: 26px;
    font-weight: 750;
    letter-spacing: -0.025em;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .count {
    color: var(--muted);
    white-space: nowrap;
  }
  .filters {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: 30px;
    padding: 0 12px;
    border-radius: 99px;
    font-size: 12.5px;
    font-weight: 500;
    color: var(--muted);
    background: var(--surface);
    border: 1px solid var(--border);
    transition:
      all 0.25s,
      transform 0.4s var(--spring);
  }
  .chip:active {
    transform: scale(0.94);
  }
  .chip em {
    font-style: normal;
    font-size: 11px;
    padding: 1px 6px;
    border-radius: 99px;
    background: rgba(255, 255, 255, 0.08);
  }
  .chip-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    border: 1.5px solid currentColor;
    transition: all 0.3s var(--spring);
  }
  .chip.on {
    color: var(--text);
    border-color: rgba(62, 224, 143, 0.35);
    background: rgba(62, 224, 143, 0.1);
  }
  .chip.on .chip-dot {
    background: var(--accent);
    border-color: var(--accent);
    box-shadow: 0 0 8px var(--accent);
  }
  .search {
    display: flex;
    align-items: center;
    gap: 7px;
    height: 30px;
    padding: 0 12px;
    border-radius: 99px;
    color: var(--faint);
    background: rgba(0, 0, 0, 0.25);
    border: 1px solid var(--border);
    transition:
      border-color 0.2s,
      width 0.4s var(--spring);
    width: 170px;
  }
  .search:focus-within {
    width: 230px;
    border-color: rgba(62, 224, 143, 0.5);
  }
  .search input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: 0;
    background: none;
    color: var(--text);
    font: inherit;
    font-size: 12.5px;
  }
  .search input::placeholder {
    color: var(--faint);
  }
  .btn.small {
    height: 30px;
    padding: 0 12px;
    font-size: 12.5px;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(170px, 1fr));
    gap: 6px;
    transition: opacity 0.3s;
  }
  .list {
    display: flex;
    flex-direction: column;
    gap: 2px;
    transition: opacity 0.3s;
  }
  .checking {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    color: var(--muted);
    white-space: nowrap;
  }
  .list-head {
    position: sticky;
    top: 0;
    z-index: 5;
    display: flex;
    align-items: center;
    gap: 12px;
    height: 34px;
    padding: 0 14px 0 12px;
    margin-bottom: 2px;
    border-bottom: 1px solid var(--border);
    background: rgba(10, 10, 13, 0.75);
    backdrop-filter: blur(16px);
    -webkit-backdrop-filter: blur(16px);
  }
  .lh-spacer {
    width: 70px; /* checkbox + thumbnail + gaps */
    flex: none;
  }
  .lh {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: 11.5px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--faint);
    transition: color 0.2s;
  }
  .lh:hover,
  .lh.on {
    color: var(--text);
  }
  .lh-name {
    flex: 1;
  }
  .lh-vis {
    flex: none;
    width: 92px;
    justify-content: center;
  }
  .lh-tracks {
    flex: none;
    width: 96px;
    justify-content: flex-end;
  }
  :global(.lh-arrow) {
    opacity: 0;
    transform: scale(0.6);
    transition:
      opacity 0.2s,
      transform 0.4s var(--spring);
  }
  :global(.lh-arrow.show) {
    opacity: 1;
    transform: none;
  }
  :global(.lh-arrow.show.flip) {
    transform: rotate(180deg);
  }
  .list.dim {
    opacity: 0.5;
    pointer-events: none;
  }
  .view-toggle {
    position: relative;
    display: flex;
    padding: 2px;
    border-radius: 9px;
    background: rgba(0, 0, 0, 0.3);
    border: 1px solid var(--border);
  }
  .view-toggle button {
    position: relative;
    z-index: 1;
    width: 32px;
    height: 24px;
    display: grid;
    place-items: center;
    color: var(--faint);
    transition: color 0.2s;
  }
  .view-toggle button.on,
  .view-toggle button:hover {
    color: var(--text);
  }
  .vt-pill {
    position: absolute;
    top: 2px;
    left: 2px;
    width: 32px;
    height: 24px;
    border-radius: 7px;
    background: rgba(255, 255, 255, 0.13);
    box-shadow: 0 1px 0 rgba(255, 255, 255, 0.08) inset;
    transition: transform 0.45s var(--spring);
  }
  .vt-pill.right {
    transform: translateX(32px);
  }
  .vis-group {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .vis-group small {
    font-size: 10.5px;
    color: var(--faint);
    text-transform: uppercase;
    letter-spacing: 0.06em;
    padding-left: 2px;
  }
  .vis-buttons {
    display: flex;
    gap: 4px;
  }
  .vis-btn {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 28px;
    padding: 0 10px;
    border-radius: 8px;
    font-size: 12.5px;
    font-weight: 500;
    color: var(--muted);
    background: var(--surface);
    border: 1px solid var(--border);
    transition:
      color 0.2s,
      background 0.2s,
      transform 0.35s var(--spring);
  }
  .vis-btn:hover {
    color: var(--text);
    background: var(--surface-3);
  }
  .vis-btn:active {
    transform: scale(0.94);
  }
  .vis-btn:disabled {
    opacity: 0.5;
    pointer-events: none;
  }
  .grid.dim {
    opacity: 0.5;
    pointer-events: none;
  }

  .skeleton {
    padding: 10px;
    animation: rise 0.5s var(--ease-out) backwards;
    animation-delay: var(--d);
  }
  .sk-cover,
  .sk-line {
    border-radius: 11px;
    background: linear-gradient(90deg, rgba(255, 255, 255, 0.04) 25%, rgba(255, 255, 255, 0.09) 50%, rgba(255, 255, 255, 0.04) 75%);
    background-size: 300% 100%;
    animation: shimmer 1.6s ease-in-out infinite;
  }
  .sk-cover {
    aspect-ratio: 1;
  }
  .sk-line {
    height: 11px;
    margin-top: 11px;
    border-radius: 6px;
    width: 80%;
  }
  .sk-line.short {
    width: 50%;
    margin-top: 7px;
  }

  .state {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    gap: 10px;
    padding: 70px 20px;
    color: var(--muted);
    max-width: 460px;
    margin: 0 auto;
  }
  .state-icon {
    width: 56px;
    height: 56px;
    border-radius: 18px;
    display: grid;
    place-items: center;
    font-size: 24px;
    font-weight: 700;
    color: var(--muted);
    background: var(--surface-2);
    border: 1px solid var(--border);
    margin-bottom: 6px;
  }
  .state-icon.err {
    color: var(--danger);
    background: rgba(255, 107, 107, 0.1);
    border-color: rgba(255, 107, 107, 0.25);
  }
  .state-title {
    color: var(--text);
    font-weight: 600;
    font-size: 16px;
  }

  /* ---------- dock ---------- */
  .dock-wrap {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 22px;
    display: flex;
    justify-content: center;
    pointer-events: none;
    z-index: 20;
    padding: 0 20px;
  }
  .dock {
    pointer-events: auto;
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 10px 10px 10px 20px;
    border-radius: 20px;
    max-width: 100%;
    background: rgba(28, 28, 36, 0.78);
    box-shadow:
      0 1px 0 rgba(255, 255, 255, 0.07) inset,
      0 20px 60px rgba(0, 0, 0, 0.6);
  }
  .dock-count {
    display: flex;
    align-items: baseline;
    gap: 6px;
    white-space: nowrap;
  }
  .num {
    display: inline-block;
    font-size: 20px;
    font-weight: 750;
    font-variant-numeric: tabular-nums;
    color: var(--accent);
  }
  .lbl {
    color: var(--muted);
  }
  .divider {
    width: 1px;
    align-self: stretch;
    background: var(--border);
    margin: 4px 0;
  }
  .dock-folder {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
    padding: 6px 10px;
    border-radius: 10px;
    color: var(--muted);
    text-align: left;
    transition: background 0.2s;
  }
  .dock-folder:hover {
    background: var(--surface-2);
  }
  .folder-text {
    display: flex;
    flex-direction: column;
    min-width: 0;
    line-height: 1.25;
  }
  .folder-text small {
    font-size: 10.5px;
    color: var(--faint);
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }
  .folder-path {
    color: var(--text);
    font-size: 12.5px;
    max-width: 220px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    direction: rtl;
    text-align: left;
  }
  .change {
    font-size: 12px;
    color: var(--accent);
    font-weight: 500;
  }
  .dock .btn.primary {
    height: 42px;
    padding: 0 20px;
    border-radius: 13px;
  }

  @keyframes shimmer {
    from {
      background-position: 100% 0;
    }
    to {
      background-position: -100% 0;
    }
  }
  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(18px) scale(0.96);
    }
    to {
      opacity: 1;
      transform: none;
    }
  }

  @media (max-width: 980px) {
    .brand span {
      display: none;
    }
  }
</style>

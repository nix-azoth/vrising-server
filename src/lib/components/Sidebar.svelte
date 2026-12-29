<script lang="ts">
    import { page } from '$app/state';
    import logo from '#lib/assets/logo.png';
    import { Server, SlidersHorizontal, CalendarClock, Activity, Settings } from '@lucide/svelte';

    const links = [
        { href: '/servers',  label: 'Servidores',    icon: Server            },
        { href: '/settings', label: 'Configurações', icon: SlidersHorizontal },
        { href: '/schedule', label: 'Agenda',        icon: CalendarClock     },
        { href: '/monitor',  label: 'Monitor',       icon: Activity          }
    ];
</script>

{#snippet item(href: string, label: string, Icon: typeof Server)}
    <a href="{href}" aria-current={page.url.pathname.startsWith(href) ? 'page' : undefined}>
        <Icon size={18} />
        {label}
    </a>
{/snippet}

<nav>
    <div class="drag" data-tauri-drag-region>
        <img src={logo} alt="" />
        <span>V Rising Server</span>
    </div>

    {#each links as link}
        {@render item(link.href, link.label, link.icon)}
    {/each}

    <div class="bottom">
        {@render item('/app', 'Aplicativo', Settings)}
    </div>
</nav>

<style>
    .drag {
        display: flex;
        align-items: center;
        gap: 10px;
        height: 32px;
        flex-shrink: 0;
        margin: -12px 0 12px;
        padding: 0 20px;
        font-size: 13px;
        white-space: nowrap;
        user-select: none;
    }

    .drag img {
        width: 18px;
        height: 18px;
        object-fit: contain;
    }

    .drag > * {
        pointer-events: none;
    }

    nav {
        display: flex;
        flex-direction: column;
        gap: 4px;
        padding: 12px 0;
        background: linear-gradient(90deg, rgb(11 10 16 / 0.95), rgb(11 10 16 / 0.6));
        border-right: 1px solid rgb(207 224 242 / 0.12);
    }

    a {
        display: flex;
        align-items: center;
        gap: 12px;
        padding: 11px 20px;
        color: var(--muted);
        font: 600 14px var(--font-heading);
        letter-spacing: 0.04em;
        text-decoration: none;
    }

    a:hover {
        color: var(--silver);
    }

    a[aria-current='page'] {
        color: #fff;
        background: linear-gradient(90deg, rgb(163 22 46 / 0.45), transparent);
        box-shadow: inset 2px 0 var(--crimson);
    }

    a:focus-visible {
        outline: 2px solid var(--silver);
        outline-offset: -2px;
    }

    .bottom {
        margin-top: auto;
    }
</style>
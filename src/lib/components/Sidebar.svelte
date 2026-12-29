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
    <a
            {href}
            aria-current={page.url.pathname.startsWith(href) ? 'page' : undefined}
            class="flex items-center gap-3 px-5 py-2.75 font-heading text-sm/normal font-semibold tracking-wider text-muted hover:text-silver
               from-crimson/45 current:bg-linear-to-r current:text-white current:shadow-[inset_2px_0_var(--color-crimson)]"
    >
        <Icon size={18} />
        {label}
    </a>
{/snippet}

<nav class="flex flex-col gap-1 border-r border-silver/12 bg-linear-to-r from-night/95 to-night/60 py-3">
    <div
            class="-mt-3 mb-3 flex h-8 shrink-0 items-center gap-2.5 px-5 text-[13px] whitespace-nowrap select-none *:pointer-events-none"
            data-tauri-drag-region
    >
        <img src={logo} alt="" class="size-4.5 object-contain" />
        <span>V Rising Server</span>
    </div>

    {#each links as link}
        {@render item(link.href, link.label, link.icon)}
    {/each}

    <div class="mt-auto">
        {@render item('/app', 'Aplicativo', Settings)}
    </div>
</nav>
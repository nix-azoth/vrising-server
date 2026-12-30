import {Activity, CalendarClock, Server, SlidersHorizontal} from "@lucide/svelte";

export const links = [
    { href: '/servers',  label: 'Servidores',    icon: Server            },
    { href: '/settings', label: 'Configurações', icon: SlidersHorizontal },
    { href: '/schedule', label: 'Agenda',        icon: CalendarClock     },
    { href: '/monitor',  label: 'Monitor',       icon: Activity          }
];
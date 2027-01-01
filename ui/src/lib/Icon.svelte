<script lang="ts" module>
  // Tracés originaux, grille 20 × 20, trait 1,5.
  const paths = {
    home: 'M3 9.5 10 4l7 5.5V16a1 1 0 0 1-1 1h-3.5v-4.5h-5V17H4a1 1 0 0 1-1-1z',
    lab: 'M10 2.5v3M10 14.5v3M2.5 10h3M14.5 10h3M10 10l3.2-3.2M16 10a6 6 0 1 1-12 0 6 6 0 0 1 12 0z',
    curves: 'M3 3v14h14M5.5 14.5c5 0 4.500-9 10.500-9.500',
    triggers: 'M5 16V9.500C5 6 7.500 4 11 4h4v3.500c-3 0-4 1.500-4 4V16zM5 12.500h6',
    buttons: 'M10 5.500a1.800 1.800 0 1 1 0-.01M10 16.500a1.800 1.800 0 1 1 0-.01M4.500 11a1.800 1.800 0 1 1 0-.01M15.500 11a1.800 1.800 0 1 1 0-.01',
    calibration: 'M4 6V4h2M14 4h2v2M16 14v2h-2M6 16H4v-2M10 7v6M7 10h6',
    diagnostic: 'M2.500 10.500h3.500l2-5.500 3.500 10 2-4.500h4',
    profiles: 'M4 5h12M4 10h12M4 15h7M14.500 13v4M12.500 15h4',
    settings: 'M3 6h7M14 6h3M12 4v4M3 14h3M10 14h7M8 12v4',
    update: 'M10 3.500v9M6 9l4 4 4-4M4 16.500h12',
    menu: 'M3.500 5.500h13M3.500 10h13M3.500 14.500h13',
    reset: 'M4.500 8.500A6 6 0 1 1 4 11.500M4 4.500v4h4',
    undo: 'M7 4 3.500 7.500 7 11M3.500 7.500H12a4.200 4.200 0 0 1 0 8.500H8',
    redo: 'M13 4l3.500 3.500L13 11M16.500 7.500H8a4.200 4.200 0 0 0 0 8.500h4',
    info: 'M10 9v4.500M10 6.500v.01M17 10a7 7 0 1 1-14 0 7 7 0 0 1 14 0z',
    warn: 'M10 3.500 17.500 16h-15zM10 8.500v3.500M10 14v.01',
    ok: 'M4 10.500 8 14.500 16 6',
    error: 'M6 6l8 8M14 6l-8 8',
    stop: 'M7 3h6l4 4v6l-4 4H7l-4-4V7zM7 10h6',
    pause: 'M7 5v10M13 5v10',
    play: 'M7 4.500v11l8.500-5.500z',
    plus: 'M10 4v12M4 10h12',
    minus: 'M4 10h12',
    trash: 'M4 6h12M8 6V4h4v2M6 6l.700 10h6.600L14 6',
    copy: 'M7 7h9v9H7zM4 13V4h9',
    right: 'M4 10h11M11 6l4 4-4 4',
    chevron: 'M8 5l5 5-5 5',
    left: 'M16 10H5M9 6l-4 4 4 4',
    down: 'M5 8l5 5 5-5',
    pin: 'M7 3h6M8 3v5l-2.500 3h9L12 8V3M10 11v6',
    plug: 'M7 3v4M13 3v4M5 7h10v3a5 5 0 0 1-10 0zM10 15v3',
    panel: 'M3 4h14v12H3zM12.500 4v12',
  } as const;
  export type IconName = keyof typeof paths;
</script>

<script lang="ts">
  let { name, size = 18 }: { name: IconName; size?: number } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d={paths[name]} /></svg>

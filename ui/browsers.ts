// The first browsers with light-dark(): the build keeps it as written, because its lowering resolves
// every token once at :root, so neither a subtree's data-theme nor its page's color-scheme applies.
export const cssTarget = ['chrome123', 'edge123', 'firefox120', 'safari17.5', 'ios17.5'];

// The diagrams on this site (docs/user-guide/website-kit.md) follow Material's
// light and dark switch, which is not the reader's system setting: each
// <af-diagram> is given the theme the page shows.
const scheme = () => (document.body.dataset.mdColorScheme === 'slate' ? 'dark' : 'light');
const follow = () => {
  for (const diagram of document.querySelectorAll('af-diagram')) diagram.setAttribute('theme', scheme());
};
new MutationObserver(follow).observe(document.body, { attributes: true, attributeFilter: ['data-md-color-scheme'] });
follow();

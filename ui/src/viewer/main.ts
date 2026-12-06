// The interactive page's script (X3 of docs/roadmap/diagram-export.md): reads
// the page's data block and shows the diagram in the element it names. Built
// as one classic script that the core puts in the page, named by its SHA-256
// in the page's Content-Security-Policy (DX14).

import { isUnread, readData } from './data';
import { mount, refuse } from './viewer';

const host = document.getElementById('case');
const block = document.getElementById('af-data');
if (host && block) {
  const read = readData(block.textContent ?? '');
  if (isUnread(read)) refuse(host, read, document.documentElement.lang);
  else mount(host, read);
}

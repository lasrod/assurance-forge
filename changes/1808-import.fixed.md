- **Importing a GSN Metamodel file says what it cannot carry.** A line that
  holds an assurance claim point or an identifier the import would drop, a
  line to an element the file does not hold, a Strategy's line to an element
  of another file, and a name or description of another tool's are refused,
  each named. A description keeps its id (#1808).
- Moving an element, or making a Strategy the reasoning of its line, is refused
  where the line also names an element of another file, which the edit would
  drop or carry to another line unseen (#1808).

- **A contract cites the module you chose.** When a module and one around it
  both publish an element, an away element added in a contract module goes
  through the interface of the module it was chosen in, where the first one
  was always taken. An agent names it with `module` (#1771).
- **A contract is read by its own participants.** The contract table names the
  module an element was cited through, a participant named by its module lends
  only what that module's own interface publishes, and a reference to a contract
  does not stand for a goal of the contract's own (#1771).

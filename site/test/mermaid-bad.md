# Diagrams Mermaid cannot read

The test of `mermaid.mjs`: `node site/test/mermaid.mjs <root> --bad site/test/mermaid-bad.md`
fails if any diagram here is read without an error. Not a note; outside the area folders.

A colon in a Gantt task name ends the name there; with a comma after it, the chart
parses, then its tasks do not compile.

```mermaid
gantt
  dateFormat HH:mm
  axisFormat %H:%M
  section Build
  gen: headers :g1, 00:01, 5m
  cc: code, more :g2, after g1, 10m
```

A semicolon ends a sequence message early.

```mermaid
sequenceDiagram
  A->>B: check the limits; then patch
```

An edge to nowhere, in a list item:

1. The flowchart:

   ```mermaid
   flowchart LR
     A --> B -->
   ```

An unknown diagram type, in a block quote:

> ~~~mermaid
> flowchat LR
>   A --> B
> ~~~

A diagram shown as text inside another fence is no diagram, so this one,
which Mermaid can read, is not checked:

````markdown
```mermaid
flowchart LR
  A --> B
```
````

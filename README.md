# reproduce-reentry

Standalone Dioxus web reproduction for a synchronous render reentry panic:

```text
RefCell already borrowed
```

Run it next to the Dioxus checkout:

```sh
dx run --web --addr 127.0.0.1 --port 9992
```

Then open `http://127.0.0.1:9992` and click `Trigger render reentry`.

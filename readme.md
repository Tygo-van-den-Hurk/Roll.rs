# Roll.rs

A CLI to roll dice for when you accidentally forgot your dice at home.

- Roll any sided dice:

  ```Shell
  $ roll d49
  38
  ```

- Add modifiers:

  ```Shell
  $ roll d20+5
  21
  ```

- They can even be negative:

  ```Shell
  $ roll d20-5
  3
  ```

- Roll multiple dice:

  ```Shell
  $ roll d20 d20
  - d20: 16
  - d20: 17
  ```

- Make it crazy:

  ```Shell
  $ roll 1d20-3d4+2
  10
  ```
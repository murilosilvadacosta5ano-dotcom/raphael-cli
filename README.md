<p align="center"><strong>Raphael CLI</strong> is a coding agent from OpenAI that runs locally on your computer.
<p align="center">
  <img src="https://github.com/openai/raphael/blob/main/.github/raphael-cli-splash.png" alt="Raphael CLI splash" width="80%" />
</p>
</br>
If you want Raphael in your code editor (VS Code, Cursor, Windsurf), <a href="https://developers.openai.com/raphael/ide">install in your IDE.</a>
</br>If you want the desktop app experience, run <code>raphael app</code> or visit <a href="https://chatgpt.com/raphael?app-landing-page=true">the Raphael App page</a>.
</br>If you are looking for the <em>cloud-based agent</em> from OpenAI, <strong>Raphael Web</strong>, go to <a href="https://chatgpt.com/raphael">chatgpt.com/raphael</a>.</p>

---

## Quickstart

### Installing and running Raphael CLI

Run the following on Mac or Linux to install Raphael CLI:

```shell
curl -fsSL https://chatgpt.com/raphael/install.sh | sh
```

Run the following on Windows to install Raphael CLI:

```
powershell -ExecutionPolicy ByPass -c "irm https://chatgpt.com/raphael/install.ps1 | iex"
```

Raphael CLI can also be installed via the following package managers:

```shell
# Install using npm
npm install -g @openai/raphael
```

```shell
# Install using Homebrew
brew install --cask raphael
```

Then simply run `raphael` to get started.

<details>
<summary>You can also go to the <a href="https://github.com/openai/raphael/releases/latest">latest GitHub Release</a> and download the appropriate binary for your platform.</summary>

Each GitHub Release contains many executables, but in practice, you likely want one of these:

- macOS
  - Apple Silicon/arm64: `raphael-aarch64-apple-darwin.tar.gz`
  - x86_64 (older Mac hardware): `raphael-x86_64-apple-darwin.tar.gz`
- Linux
  - x86_64: `raphael-x86_64-unknown-linux-musl.tar.gz`
  - arm64: `raphael-aarch64-unknown-linux-musl.tar.gz`

Each archive contains a single entry with the platform baked into the name (e.g., `raphael-x86_64-unknown-linux-musl`), so you likely want to rename it to `raphael` after extracting it.

</details>

### Using Raphael with your ChatGPT plan

Run `raphael` and select **Sign in with ChatGPT**. We recommend signing into your ChatGPT account to use Raphael as part of your Plus, Pro, Business, Edu, or Enterprise plan. [Learn more about what's included in your ChatGPT plan](https://help.openai.com/en/articles/11369540-raphael-in-chatgpt).

You can also use Raphael with an API key, but this requires [additional setup](https://developers.openai.com/raphael/auth#sign-in-with-an-api-key).

## Docs

- [**Raphael Documentation**](https://developers.openai.com/raphael)
- [**Contributing**](./docs/contributing.md)
- [**Installing & building**](./docs/install.md)
- [**Open source fund**](./docs/open-source-fund.md)

This repository is licensed under the [Apache-2.0 License](LICENSE).

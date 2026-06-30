export type RaphaelConfigValue = string | number | boolean | RaphaelConfigValue[] | RaphaelConfigObject;

export type RaphaelConfigObject = { [key: string]: RaphaelConfigValue };

export type RaphaelOptions = {
  raphaelPathOverride?: string;
  baseUrl?: string;
  apiKey?: string;
  /**
   * Additional `--config key=value` overrides to pass to the Raphael CLI.
   *
   * Provide a JSON object and the SDK will flatten it into dotted paths and
   * serialize values as TOML literals so they are compatible with the CLI's
   * `--config` parsing.
   */
  config?: RaphaelConfigObject;
  /**
   * Environment variables passed to the Raphael CLI process. When provided, the SDK
   * will not inherit variables from `process.env`.
   */
  env?: Record<string, string>;
};

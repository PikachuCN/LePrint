export class LabelPrintClient {
  constructor(options = {}) {
    this.baseUrl = options.baseUrl || "http://127.0.0.1:17888/api/v1";
    this.token = options.token || "";
  }

  async health() {
    return this.request("/health");
  }

  async request(path, options = {}) {
    const headers = new Headers(options.headers || {});
    if (this.token) {
      headers.set("Authorization", `Bearer ${this.token}`);
    }

    const response = await fetch(`${this.baseUrl}${path}`, {
      ...options,
      headers,
    });

    if (!response.ok) {
      throw new Error(`请求失败：${response.status}`);
    }

    return response.json();
  }
}

export class LabelPrintClient {
  constructor(options = {}) {
    this.baseUrl = options.baseUrl || "http://127.0.0.1:17888/api/v1";
    this.token = options.token || "";
  }

  async health() {
    return this.request("/health");
  }

  async getPrinters() {
    return this.request("/printers");
  }

  async getTemplates() {
    return this.request("/templates");
  }

  async preview(payload) {
    return this.request("/templates/preview", {
      method: "POST",
      body: JSON.stringify(payload),
    });
  }

  async print(payload) {
    return this.request("/print/jobs", {
      method: "POST",
      body: JSON.stringify(payload),
    });
  }

  onJobUpdated(jobId, callback) {
    const wsUrl = this.baseUrl
      .replace("http://", "ws://")
      .replace("https://", "wss://")
      .replace(/\/api\/v1$/, "/api/v1/events");
    const socket = new WebSocket(wsUrl);
    socket.addEventListener("message", (event) => {
      const data = JSON.parse(event.data);
      if (!jobId || data.jobId === jobId) {
        callback(data);
      }
    });
    return socket;
  }

  async request(path, options = {}) {
    const headers = new Headers(options.headers || {});
    headers.set("Content-Type", "application/json");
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

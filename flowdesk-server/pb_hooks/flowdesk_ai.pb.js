/// <reference path="../pb_data/types.d.ts" />
routerAdd("POST", "/api/flowdesk/ai/chat", (e) => {
  const host = e.request.host;
  const origin = e.request.header.get("Origin");
  const loopback = /^(?:127\.0\.0\.1|localhost|\[::1\])(?::\d+)?$/i;
  if (!["127.0.0.1", "::1"].includes(e.remoteIP()) || !loopback.test(host) ||
      !["http://" + host, "https://" + host].includes(origin) ||
      e.request.header.get("X-FlowDesk-Client") !== "workbench") {
    return e.json(403, { code: "local_only" });
  }
  e.response.header().set("Cache-Control", "no-store");

  const input = new DynamicModel({ endpoint: "", apiKey: "", allowHttpKey: false, model: "", system: "", prompt: "", image: "", maxTokens: 0 });
  try {
    e.bindBody(input);
  } catch (_) {
    return e.json(400, { code: "invalid_request" });
  }
  const target = /^(https?):\/\/(\[[0-9a-f:.]+\]|[a-z0-9.-]+)(?::\d{1,5})?(\/[^\s?#\\]*)$/i.exec(input.endpoint);
  if (!target || input.endpoint.length > 2048 || !target[3].endsWith("/chat/completions") ||
      !/^[\x21-\x7e]{0,2048}$/.test(input.apiKey) || !input.model.trim() || input.model.length > 200 ||
      !input.prompt.trim() || input.prompt.length > 26000 || input.system.length > 2400 ||
      input.image.length > 900000 || (input.image && !/^data:image\/jpeg;base64,[A-Za-z0-9+/]+={0,2}$/.test(input.image)) ||
      ![128, 1024, 2048].includes(input.maxTokens)) {
    return e.json(400, { code: "invalid_request" });
  }
  if (input.apiKey && target[1].toLowerCase() === "http" && !loopback.test(target[2]) && input.allowHttpKey !== true) {
    return e.json(400, { code: "http_key_confirmation_required" });
  }
  const headers = { "Content-Type": "application/json", Accept: "application/json" };
  if (input.apiKey) headers.Authorization = "Bearer " + input.apiKey;
  const messages = [{ role: "user", content: input.image ? [
    { type: "text", text: input.prompt },
    { type: "image_url", image_url: { url: input.image } }
  ] : input.prompt }];
  if (input.system) messages.unshift({ role: "system", content: input.system });
  const completion = { model: input.model, messages, stream: false };
  const limitField = target[2].toLowerCase() === "api.openai.com" ? "max_completion_tokens" : "max_tokens";
  completion[limitField] = input.maxTokens;
  try {
    const upstream = $http.send({ url: input.endpoint, method: "POST", headers: headers, body: JSON.stringify(completion), timeout: 110 });
    if (upstream.statusCode < 200 || upstream.statusCode >= 300) {
      return e.json(502, { code: "upstream_error", upstreamStatus: upstream.statusCode });
    }
    const message = upstream.json?.choices?.[0]?.message?.content;
    if (typeof message !== "string" || !message.trim()) {
      return e.json(502, { code: "invalid_response" });
    }
    return e.json(200, { text: message });
  } catch (_) {
    return e.json(502, { code: "upstream_unreachable" });
  }
}, $apis.bodyLimit(1100 * 1024), $apis.skipSuccessActivityLog());

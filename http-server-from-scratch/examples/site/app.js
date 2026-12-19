const form = document.querySelector("form");
const method = document.querySelector("#method");
const message = document.querySelector("#message");
const result = document.querySelector("#result");
document.querySelector("#address").textContent = location.host || "Open through your server";

function preview() {
  const text = message.value;
  const bytes = new TextEncoder().encode(text);
  const post = method.value === "POST";
  const path = post ? "/echo" : "/echo/" + encodeURIComponent(text);
  document.querySelector("#count").textContent =
    Array.from(text).length + " Unicode code points · " + bytes.length + " UTF-8 bytes";
  document.querySelector("#request").textContent =
    method.value + " " + path + (post ? "\n\n" + text : "");
  return {path, options: {method: method.value, body: post ? bytes : undefined}};
}

form.addEventListener("input", () => {
  preview();
  result.textContent = "Waiting for a request.";
});
form.addEventListener("submit", async event => {
  event.preventDefault();
  const {path, options} = preview();
  if (location.protocol === "file:") {
    result.textContent = "Serve examples/site and open /files/index.html on localhost.";
    return;
  }
  // URL parsers normalize dot segments before sending the request.
  if (options.method !== "POST" && [".", ".."].includes(message.value)) {
    result.textContent = "The browser normalizes dot segments. Try POST for this message.";
    return;
  }
  for (const element of form.elements) element.disabled = true;
  result.textContent = "Waiting for your server…";
  try {
    const response = await fetch(path, {...options, cache: "no-store", signal: AbortSignal.timeout(8000)});
    const data = new Uint8Array(await response.arrayBuffer());
    const hex = Array.from(data, b => b.toString(16).padStart(2, "0")).join(" ");
    result.textContent = [
      response.status + " " + response.statusText,
      "Content-Length: " + (response.headers.get("Content-Length") ?? "missing"),
      "Received: " + data.length + " bytes",
      "",
      data.length ? new TextDecoder().decode(data) : "(empty body)",
      hex,
    ].join("\n");
  } catch (error) {
    result.textContent = error.message + "\nCheck the server terminal and your browser’s Network tab.";
  } finally {
    for (const element of form.elements) element.disabled = false;
  }
});
preview();

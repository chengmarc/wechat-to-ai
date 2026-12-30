// Fills each .chat with its messages: [text, left, top, tilt in degrees, sent by me]. All of it is made up.
const chats = {
  group: [
    ["在吗在吗", 60, 96, -3], ["谁看了那个演示", 10, 172, 2], ["又跌了…", 120, 246, -2], ["周四有人吗", 30, 320, 3],
    ["几点？", 196, 392, -3], ["+1 +1 +1", 24, 418, -2], ["前面聊啥了", 92, 490, 2],
  ],
  private: [
    ["周六有空吗", 16, 92, -2], ["有啊", 196, 166, 2, true], ["老地方？", 34, 240, 2], ["行 几点", 168, 314, -2, true],
    ["七点吧", 20, 388, -2], ["带上相机", 150, 462, 2, true],
  ],
};
for (const chat of document.querySelectorAll(".chat")) {
  for (const [text, left, top, tilt, mine] of chats[chat.dataset.chat]) {
    const bubble = document.createElement("div");
    bubble.className = mine ? "bubble me" : "bubble";
    bubble.style.cssText = `left:${left}px;top:${top}px;transform:rotate(${tilt}deg)`;
    bubble.textContent = text;
    chat.append(bubble);
  }
}

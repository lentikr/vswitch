import re

def to_unicode_escape(text):
  # 使用列表推导式和 f-string，非常简洁
  return "".join([f"\\u{{{ord(char):X}}}" for char in text])

def from_unicode_escape(text):
  # 使用 re.sub 和一个 lambda 函数来处理每个匹配项
  return re.sub(r'\\u\{([0-9A-Fa-f]+)\}', lambda m: chr(int(m.group(1), 16)), text)

chinese_text = "无法确定项目根目录"
escaped_text = to_unicode_escape(chinese_text)
print(escaped_text)

unescaped_text = from_unicode_escape(r"\u{672A}\u{627E}\u{5230} vswitch \u{540C}\u{7EA7}\u{76EE}\u{5F55}\u{4E2D}\u{7684} versions\u{6587}\u{4EF6}\u{5939}")
print(unescaped_text)
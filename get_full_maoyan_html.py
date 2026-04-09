import requests

url = 'https://piaofang.maoyan.com/rankings/year?year=2025'

# 添加请求头模拟浏览器
headers = {
    'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/91.0.4472.124 Safari/537.36',
    'Accept': 'text/html,application/xhtml+xml,application/xml;q=0.9,image/webp,*/*;q=0.8',
    'Accept-Language': 'zh-CN,zh;q=0.8,en-US;q=0.5,en;q=0.3',
    'Accept-Encoding': 'gzip, deflate, br',
    'Connection': 'keep-alive',
    'Upgrade-Insecure-Requests': '1',
    'Cache-Control': 'max-age=0'
}

response = requests.get(url, headers=headers)

with open('maoyan_2025_full.html', 'w', encoding='utf-8') as f:
    f.write(response.text)

print('HTML文件已保存到 maoyan_2025_full.html')
print(f'文件大小: {len(response.text)} 字符')
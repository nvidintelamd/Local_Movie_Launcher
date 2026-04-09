import re
import json
from bs4 import BeautifulSoup

# 读取完整的HTML文件
with open('maoyan_2025_full.html', 'r', encoding='utf-8') as f:
    html_content = f.read()

# 解析HTML
soup = BeautifulSoup(html_content, 'html.parser')

# 提取所有ul标签
ul_tags = soup.select('ul.row')

# 存储结果
movies = []

# 遍历每个ul标签
for ul in ul_tags:
    # 跳过标题行
    if '排名' in ul.text:
        continue
    
    # 获取data-com属性
    data_com = ul.get('data-com')
    if data_com:
        # 提取href
        href_match = re.search(r"href:'(.*?)'", data_com)
        if href_match:
            href = href_match.group(1)
            # 构建完整URL
            url = f"https://piaofang.maoyan.com{href}"
            
            # 提取li内容
            li_tags = ul.find_all('li')
            if len(li_tags) >= 5:
                # 排名
                rank = li_tags[0].text.strip()
                # 片名
                name = li_tags[1].find('p', class_='first-line').text.strip()
                # 票房
                box = li_tags[2].text.strip()
                
                # 构建电影信息字典
                movie_info = {
                    'rank': rank,
                    'name': name,
                    'box': f"{box}万元",
                    'url': url
                }
                
                movies.append(movie_info)

# 输出JSON文件
with open('maoyan_2025_movies.json', 'w', encoding='utf-8') as f:
    json.dump(movies, f, ensure_ascii=False, indent=2)

print(f"成功提取了{len(movies)}部电影的信息，已保存到maoyan_2025_movies.json文件中")
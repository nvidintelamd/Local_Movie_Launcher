import json

# 读取 JSON 文件
with open('maoyan_2025_movies.json', 'r', encoding='utf-8') as f:
    movies = json.load(f)

# 提取所有电影名称
names = [movie['name'] for movie in movies]

# 写入 TXT 文件
with open('movie_names.txt', 'w', encoding='utf-8') as f:
    for name in names:
        f.write(name + '\n')

print(f'成功提取了{len(names)}部电影的名称，已保存到 movie_names.txt 文件中')

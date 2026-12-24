<div align="center">

<img src="build/icon.png" width="128" height="128" alt="TerraForge Icon" />

# TerraForge

**Перенос реальной карты мира в Minecraft Java Edition с максимальной детализацией.**  
Собран на **Electron + React + TypeScript + Rust**, оформлен в стиле **Obsidian Glass UI**.

![Version](https://img.shields.io/badge/version-1.6.0-ffffff?style=flat-square&labelColor=09090b)
![Platform](https://img.shields.io/badge/platform-Windows%20x64-ffffff?style=flat-square&labelColor=09090b)
![Minecraft](https://img.shields.io/badge/Minecraft-1.18.2%20--%201.21.5-ffffff?style=flat-square&labelColor=09090b)
![Engine](https://img.shields.io/badge/engine-Rust%20geo--core-ffffff?style=flat-square&labelColor=09090b)
![License](https://img.shields.io/badge/license-MIT-ffffff?style=flat-square&labelColor=09090b)

</div>

---

## Возможности

- **Реальные источники данных (без API-ключей):**
  - **AWS Terrarium DEM** — реальные высоты, рельеф, скалистые склоны, снежная линия и глубокая стратиграфия до `-64Y`.
  - **OpenStreetMap (Overpass API)** — здания, дороги, мосты, тоннели, ж/д, водоёмы, парки, леса, деревья и уличная мебель.
  - **ESRI World Imagery** — подбор ближайшего блока Minecraft по спутниковому RGB-цвету поверхности.
- **Умная генерация зданий:**
  - 4-уровневое определение высоты: `height` (с единицами `m`/`ft`) → `building:levels` + `roof:levels` с учётом типа здания → эвристика по площади фундамента → интерполяция по соседним размеченным зданиям.
  - Автоподбор крыш (`flat` с парапетами и вентблоками, `gabled`, `hipped`, `pyramidal`, `dome`), цоколь, карниз, витрины для магазинов, остекление офисов, перекрытия и освещение интерьеров.
- **Инфраструктура и природа:**
  - Дороги с разметкой, тротуарами, бордюрами, старением асфальта, фонарями, мостами и тоннелями.
  - Железные дороги с гравийной подушкой и опорами контактной сети.
  - Реки со сглаженным уровнем воды (без песчаных ступенек), озёра, пруды, фонтаны, водоросли и кувшинки.
  - Точные деревья OSM, заполнение лесов и парков (дуб, берёза, ель, тёмный дуб, вишня, акация), цветы, поля с посевами и автоподбор биомов Minecraft.
- **Интерактивная карта мира:**
  - Слои: **OSM Live**, **2GIS**, **Google Гибрид**, **Google Схема**, **ESRI Спутник**, **Obsidian Dark**, **OpenTopoMap**.
  - Живой поиск с автодополнением (Nominatim RU) и выделение любой области рамкой.
  - Готовые пресеты: Москва (Кремль), Санкт-Петербург, Манхэттен, Париж, Токио (Сибуя), Швейцарские Альпы.
- **Прямой экспорт Anvil (`.mca`):**
  - Чистый Rust NBT-энкодер, валидные `WorldGenSettings.dimensions` и `DataPacks` для Minecraft **1.20.4 – 1.21.4**.
  - Автоматическая генерация `level.dat`, `icon.png` и затенённого превью `terraforge_preview.png`.
- **Автообновления через GitHub Releases:**
  - Встроенный `electron-updater` проверяет новые релизы на GitHub, скачивает и устанавливает обновления прямо из заголовка окна.

---

## Установка и сборка из исходников

```bash
git clone https://github.com/mtpssss/TerraForge.git
cd TerraForge
npm install
npm run build:all
npm start
```

Сборка Windows `.exe` (NSIS-установщик с автообновлениями + портативная версия):

```bash
npm run build:exe
```

## Выпуск нового релиза (автообновление)

Обновите `version` в `package.json` и запушьте тег:

```bash
git tag v1.0.1
git push origin v1.0.1
```

GitHub Actions автоматически соберёт `geo-core.exe`, `TerraForge-Setup-*.exe`, `TerraForge-*.exe` и `latest.yml` и опубликует релиз — все установленные копии получат уведомление об обновлении.

---

## Лицензия

[MIT](LICENSE)

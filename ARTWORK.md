# Inkstep artwork

Copyright © 2026 Chi-An-Chen. All rights reserved.

The [MIT license](LICENSE) covers Inkstep's general-purpose software and its text documentation. The character, its model, icons and animation artwork are separate. The MIT license does not grant rights to those works.

| Reserved work | Location |
| --- | --- |
| Black cat design, procedural model, poses and animation curves | [assets/kitten.rs](https://github.com/Chi-An-Chen/inkstep/blob/main/assets/kitten.rs) |
| App icon portrait and tile | [assets/icon.rs](https://github.com/Chi-An-Chen/inkstep/blob/main/assets/icon.rs), `docs/Inkstep-icon.png` |
| Menu bar cat silhouette | [assets/menu-icon.inc](https://github.com/Chi-An-Chen/inkstep/blob/main/assets/menu-icon.inc) |
| Rendered frames and application icons | `assets/ink.pack`, `assets/Inkstep.icns`, `assets/Inkstep.ico` |
| Illustrated city and window scene | [assets/window.inc](assets/window.inc) |
| Native settings preview | [docs/Inkstep-window.gif](docs/Inkstep-window.gif) |
| Animated preview | [docs/Inkstep.gif](https://github.com/Chi-An-Chen/inkstep/blob/main/docs/Inkstep.gif) |

The model and the menu drawing are stored as source so the included art can be inspected and reproduced. The same exclusions apply to the character model previously located at `studio/src/kitten.rs`, the cat drawing formerly embedded in `src/menu.inc`, and renders of those designs, whatever the file format. The generic [renderer](https://github.com/Chi-An-Chen/inkstep/blob/main/studio/src/render.rs), [animation controller](https://github.com/Chi-An-Chen/inkstep/blob/main/core/src/lib.rs), [atlas reader](https://github.com/Chi-An-Chen/inkstep/blob/main/src/atlas.rs) and platform integration code are MIT-licensed.

The desktop executables embed the frame atlas. To distribute your own build under MIT alone, replace the reserved artwork, including the model, skyline, rendered frames, previews and icons, with your own assets. Otherwise, obtain permission from the rights holder before reusing or redistributing the artwork or a build containing it. This notice does not limit rights provided by applicable law or by the terms of the hosting service. Third-party components retain [their own licenses](THIRD-PARTY-NOTICES.txt).

## 美術授權範圍

Inkstep 的通用程式碼與文字文件採 MIT 授權。黑貓設計、程序式模型、姿勢、動畫曲線、圖集、窗景插畫、選單列圖案、應用程式圖示和預覽動畫由 Chi-An-Chen 保留所有權利。上表列出對應檔案。以程式描述的造型與動畫同樣屬於美術範圍。

桌面執行檔已內嵌黑貓影格。若要只依 MIT 授權散布自行建置的版本，請替換上述保留權利的素材。重用或散布原美術或包含這些美術的成品，請先取得權利人許可。適用法律及代管服務條款另有規定時，從其規定。

# [PL] Anomaly Research Group
W zadaniu dostajemy listę pół miliona możliwych seedów oraz link do filmiku na Youtubie.

## 1. Filmiki

### a) Weird Structure 14/03/26
W opisie filmu można znaleźć zakodowany ROT13 link do kolejnego filmiku: uggcf://lbhgh.or/k5XnAKLOK_b

Sam filmik przedstawia osobę, która napotyka ukryte przejście w górze, a w środku znajduje schody w dół. Dodatkowo od początku filmu można zauważyć, że jest włączony podgląd granic chunków. Gracz schodzi na dół i idzie korytarzem. To jest pierwsza część zadania - należy zapisać ułożenie bedrocka w celu znalezienia koordynatów. Następnie gracz wchodzi do portalu i idzie długim korytarzem, na końcu którego przechodzi przez portal i wychodzi w jungle temple. Dzięki granicom chunków łatwo jest ustalić ile kratek gracz przeszedł i jaka jest relatywna odległość jungle temple od chunku z widocznym bedrockiem.

### b) 2026/03/14 19:37:34
W opisie jest podana wersja świata: 1.12.2

Na tym filmiku gracz wraca do tunelu, znajduje tajemne przejście, a ono prowadzi do zniszczonej piramidy. Ten filmik pozwala na ustalenie relatywnej odległości kolejnej struktury od chunku z widocznym bedrockiem.

## 2. Rozwiązanie

### a) Bedrock
W celu ustalenia koordynatów początkowego chunku, można użyć narzędzia https://github.com/DaMatrix/TerrainFinder/

Po odpaleniu należy w okienku zaznaczyć następujący układ bedrocka:
```
****************
****************
****************
****************
***************-
***************+
***************-
****+--+--*****-
****-****+*****-
****-****-*****-
*-+--****+*****-
*-*******--++---
*+**************
*+**************
****************
```
Gdzie * oznacza wildcard, + pewny bedrock, a - brak bedrocka.

Po odpaleniu programu wyskakuje okienko z koordynatami: `x = 14336, z = -14832`

Więc można ustalić, że koordynaty portalu to: `x = 14330, z = -14820`

### b) Jungle temple
Na filmiku można policzyć, że jungle temple znajduje się x+91 i z+37 kratek netherowych od początkowego portalu. Kierunek świata można ustalić na podstawie kamiennych cegieł, które zawsze zwrócone są w tę samą stronę. Po przemnożeniu różnicy przez 8 (1 kratka w netherze = 8 w overworldzie), otrzymamy przybliżone koordynaty:
`x = 15057, z = -14522`

### c) Piramida
Należy zrobić to samo co z jungle temple i powinno otrzymać się przybliżone koordynaty:
`x = 14560, z = -14288`

## 3. Znalezienie seeda
Do szukania polecam użyć narzędzia cubiomes (https://github.com/cubitect/cubiomes-viewer), które w łatwy sposób pozwala szukać seedów. 
Po wybraniu wersji, ustawieniu odpowiednich warunków położenia struktur oraz załadowaniu seedów do przeszukania z pliku, program powinien wypluć tylko jeden ostateczny seed:
`-5995508255102484870`

Teraz już tylko wystarczy stworzyć flagę: `BtSCTF{-5995508255102484870}`

---

# [ENG] Anomaly Research Group
In this challenge we are given list of half a million seeds and a link to video on Youtube.

## 1. Videos

### a) Weird Structure 14/03/26
In the video description we get url to another video encoded in ROT13: uggcf://lbhgh.or/k5XnAKLOK_b

Video showcases the player that finds a hidden tunnel in the mountain. Inside there are ladders to the bottom of the world. Additionaly, from the beggining of video, chunk borders are shown. Player gets to the bottom and goes through a tunnel. This is the first part of a challenge - bedrock pattern must be written down. Later player goes through a portal and enters a long tunnel that at the end is another portal linked to the jungle temple. Thanks to chunk borders it's somewhat easy to calculate how many blocks the player has travelled and what is a relative distance between jungle temple and chunk with visible bedrock. 

### b) 2026/03/14 19:37:34
In the video description we get used minecraft version which is 1.12.2 

In this video the player goes back to the tunnel and finds a secret way to a broken desert pyramid. This video allows to calculate relative distance to another structure from chunk with visible bedrock. 

## 2. Solution

### a) Bedrock
In order to get coordinates of starting chunk I recommend to use a tool https://github.com/DaMatrix/TerrainFinder/

After opening gui, the bedrock pattern below must be set:
```
****************
****************
****************
****************
***************-
***************+
***************-
****+--+--*****-
****-****+*****-
****-****-*****-
*-+--****+*****-
*-*******--++---
*+**************
*+**************
****************
```
Where * means wildcard, + bedrock, and - lack of bedrock.

After running this tool a window should pop up with coordinates: `x = 14336, z = -14832`

So it is possible to calculate that entry portal is at: `x = 14330, z = -14820`

### b) Jungle temple
From the video it is possible to calculate that jungle temple is x+91 and z+37 nether blocks from starting portal. Direction can be determined based on stone bricks which are always oriented the same way. After multiplying the difference by 8 (because 1 block in the nether = 8 in the overwold) we get approximate coordinates: `x = 15057, z = -14522`

### c) Pyramid
Doing the same steps as with jungle temple results in approximate coordinates: `x = 14560, z = -14288`

## 3. Finding the seed 
For search I recommend using tool cubiomes-viewer (https://github.com/cubitect/cubiomes-viewer) which allows to search for seeds in easy way.
After choosing correct version, setting structure conditions and loading all seeds from given file with seeds, app should give only one final seed which is: `-5995508255102484870`

Now all that's left is to create a flag: `BtSCTF{-5995508255102484870}`

# [PL] My First Game

## 1. Analiza wstępna
Wielkość binarki od razu rzuca się w oczy - 99 MB jak na tak małą grę to zbrodniczy rozmiar. To zwykle wskazuje na Godot Engine, ponieważ silnik sam siebie uwzględnia w binarce.

Kolejna rzecz jaką można zrobić to sprawdzenie stringsów:
```
$ strings MyFirstGame.exe -n 7
```
pięknie pokazuje na samym końcu assety zaczynające się od `.godot`, więc pierwsze spostrzeżenie okazuje się trafne.

## 2. Dekompilacja
Narzędzie https://github.com/GDRETools/gdsdecomp bardzo łatwo pozwala na wyciągnięcie kodu źródłowego tak jak został napisany, więc dalsza analiza staje się banalnie prosta.

## 3. Wydobycie flagi
Jest tylko jeden skrypt - `node_2d.gd`, więc od razu wiadomo na czym się skupić.

### a) Długa droga
W funkcji
```gdscript
func set_col(arg):
	$Label["theme_override_colors/font_color"] = arg[5]
	var hashh = str(arg).md5_text()
	if hashh == "7a30a264369be8faf4c7860a8a5c511b":
		seedi = str(arg).hash()
		egg.seed = seedi
		$Button7.show()
```
można błyskawicznie zbruteforce'ować hasha i znaleźć seed ustawiany w generatorze `egg`. 

Następnie należy przejść grę w najoptymalniejszy sposób co powinno zwrócić teskt `CONGRATULATIONS!!!!`, a tablica `button_order` powinna się zapełnić. Dodając w skrypcie `print(order)` do każdego przycisku, można łatwo znaleźć kolejność guzików. 

Ostatnim krokiem technicznym jest zmuszenie funkcji `set_col` do ustawiania za każdym razem poprawnego seeda.

Odpalenie gry i przejście jej ponownie, a w międzyczasie (lub na końcu, a może początku) przeklikanie różowych/fioletowych przycisków w odpowiednej kolejności i zakończenie sekwencji przez wciśnięcie czarnego przycisku w lewym dolnym rogu, sprawia, że tekst przy przechodzeniu gry zmienia się na flagę.

Mamy to: `BtSCTF{h0w_d1d_y0u_f1nd_m3}`
### b) Opcja współczesna
Wklejenie kodu do jakiegoś LLMa powinno zwrócić automatyczny solver, który po odpaleniu w godocie zwraca od razu flagę. 

---

# [ENG] My First Game

## 1. Frist analysis
Binary size is the first thing that looks weird - 99 MB is too much for such a simple game. This suggests that it was made in Godot Engine, as it needs to include itself in binaries.

Next thing to do is checking strings:
```
$ strings MyFirstGame.exe -n 7
```
at the end you can see assets that start with `.godot`, so first assesment was correct.

## 2. Decompilation
Tool https://github.com/GDRETools/gdsdecomp can easily extract source code, so further analysis is trivial.

## 3. Capturing the flag
There is only one script - `node_2d.gd`, so there isn't much code to look at.

### a) The long way
Inside function
```gdscript
func set_col(arg):
	$Label["theme_override_colors/font_color"] = arg[5]
	var hashh = str(arg).md5_text()
	if hashh == "7a30a264369be8faf4c7860a8a5c511b":
		seedi = str(arg).hash()
		egg.seed = seedi
		$Button7.show()
```
you can blazingly fast bruteforce hash and get seed that's set in `egg` random number generator.

Next step is playing the game and solving all levels. At the end you should clearly see text `CONGRATULATIONS!!!!` and array `button_order` will be full. By adding `print(order)` in every button function, order can be found easily.

Last technical step is forcing `set_col` function to set correct seed everytime.

Running game and solving all levels again, and in the meantime (or at the end, or whenever) clicking pink/purple buttons in correct order and ending the sequence by clicking black button in bottom left corner makes `CONGRATULATIONS!!!!` text turn into the correct flag.

Here we go: `BtSCTF{h0w_d1d_y0u_f1nd_m3}`

### b) Modern option
Pasting source code into some LLM should result in automatic solver that after running in godot returns the flag instantly.

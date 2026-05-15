# Pinecone

W zadaniu dostajemy tekst zapisany szyfrem "czekoladka" oraz dwa obrazki z kluczem.

W siatce 3x3 każda kratka odpowiada dwóm literom alfabetu bez polskich znaków:
`AB CD EF / GH IJ KL / MN OP RS`. Kształt symbolu wskazuje kratkę, a kropka po lewej
lub prawej stronie wybiera pierwszą albo drugą literę z pary.

Dodatkowe symbole to ćwiartki znaku `X`: `T` u góry, `U` po prawej, `W` na dole,
`Y` po lewej. Litera `Z` jest zapisywana kołem.

Odczytując `challenge/tekst.png` od lewej do prawej, maksymalnie po 8 znaków w rzędzie,
dostajemy:

```text
mmmmmszyszuniedobresmacznemniammniam
```

Flaga:

```text
BtSCTF{mmmmmszyszuniedobresmacznemniammniam}
```

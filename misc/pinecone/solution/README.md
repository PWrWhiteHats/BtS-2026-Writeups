# Pinecone

In this task, we are given text written in the "czekoladka" pigpen cipher.

http://www.harcerskie.com/szyfr-czekoladka/

In a 3x3 grid, each cell corresponds to two letters of the alphabet without Polish diacritics:

`AB CD EF / GH IJ KL / MN OP RS`

The shape of the symbol indicates the cell, and a dot on the left or right side selects the first or second letter from the pair.

Additional symbols are quarters of the `X` sign: `T` at the top, `U` on the right, `W` at the bottom, `Y` on the left. The letter `Z` is written as a circle.

Reading `challenge/challenge.png` gives:

```text
mmmmmszyszuniedobresmacznemniammniam
```

Flag:

```text
BtSCTF{mmmmmszyszuniedobresmacznemniammniam}
```

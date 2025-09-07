import mknote
import markdone
import readnote
import rmnote

def menu():
    print("Welcome to Todo! Here are your options:\n1) Make a new note.\n2) Mark a note as done.\n3) Read an existing note.\n4) Remove a note.")
    choice = int(input("What would you like to do? "))
    if choice == 1:
        mknote.mknote()
    elif choice == 2:
        markdone.markdone()
    elif choice == 3:
        readnote.readnote()
    elif choice == 4:
        rmnote.rmnote()
    while choice > 4 or choice < 1:
        choice == int(input("The option you chose doesn't exist. Please try again: "))

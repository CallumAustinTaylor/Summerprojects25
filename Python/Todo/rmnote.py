import os
import readline

def completer(text, state):
    # Autocomplete for file paths
    line = readline.get_line_buffer()
    return [cfile for cfile in os.listdir('/home/callum/Documents/Coding/Python/Todo/Reminders') if cfile.startswith(text)][state]

readline.parse_and_bind("tab: complete")
readline.set_completer(completer)

def rmnote():
    choice = int(input("Would you like to:\n1) Remove a whole day?\n2) Remove a note from a day?\n "))
    if choice == 1:
        files = [f for f in os.listdir("Reminders") if os.path.isfile(os.path.join("Reminders", f))]
        print(files) 
        filetodelete = input("Which file would you like to delete? Write the full name of it, please: ")
        os.remove(f"Reminders/{filetodelete}")
    while filetodelete != files:
        filetodelete = input("That file does not exist, please try again: ")


    if choice == 2:
        allfiles2 = os.listdir("/home/callum/Documents/Coding/Python/Todo/Reminders")
        allfiles2md = allfiles2.endswith(".md")
        for indexallfiles2md, lineallfiles2md in enumerate(allfiles2md):
            print(f"{indexallfiles2 + 1}, {lineallfiles2md}")
        openfilechoice = int(input("Which file would you like to delete from? ")) - 1
        openfile2 = allfiles2md[openfilechoice] 
        with open(f"{os.path.join("/home/callum/Documents/Coding/Python/Todo/Reminders", openfile2)}", "r") as filetoopen2:
            alllinestodelete = readlines(filetoopen2)
            for index, line in enumerate(allfilestodelete):
                print(f"{index + 1} {line}")
            deleteline = int(input("Which line would you like to delete? ")) - 1
            del alllinestodelete[deleteline]


            
    while choice > 2 or choice < 1:
        choice = int(input("The option you have input is not a valid option. Please try again: "))

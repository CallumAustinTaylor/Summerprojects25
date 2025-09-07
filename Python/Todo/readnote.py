import os 

def readnote():
    remindersfiles = os.listdir("/home/callum/Documents/Coding/Python/Todo/Reminders")
    for index, mdfiles in enumerate(remindersfiles):
        if mdfiles.endswith(".md"):
            print(f"{index + 1} {mdfiles}")
    choice = int(input("Which file would you like to open? ")) - 1
    filetoread = remindersfiles[choice] 
    with open(f"{os.path.join("/home/callum/Documents/Coding/Python/Todo/Reminders", filetoread)}", "r") as fileread:
        filereadlines = fileread.readlines()
        for index, string in enumerate(filereadlines):
            print(f"{index + 1} {string}")

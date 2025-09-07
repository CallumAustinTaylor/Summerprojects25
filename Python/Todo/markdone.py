import os

def markdone():
    for notes in os.listdir('/home/callum/Documents/Coding/Python/Todo/Reminders'):
        if notes.endswith(".md"):
            openpath = os.path.join("/home/callum/Documents/Coding/Python/Todo/Reminders", notes)
            with open(f"{openpath}", "r") as filestoopen:
                alllines = filestoopen.readlines()
#alllines is an array containing every line. 
            for index, line in enumerate(alllines):
                if line.startswith(f"- [ ] "):
                    print(f"{index + 1} {line}")
            choice = int(input("Which task would you like to mark as completed? ")) - 1
            alllines[choice] = alllines[choice].replace("- [ ]", "- [x]", 1)
            with open(openpath, "w") as file:
                file.writelines(alllines)

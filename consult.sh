#!/bin/bash

# Check if consult is installed
if ! command -v consult &>/dev/null || ! command -v fzf &>/dev/null || ! command -v bat &>/dev/null || ! command -v rg &>/dev/null; then
    echo "Please install consult, fzf, bat, and rg first."
    return 1
fi

# Entry list: recent directories
fj() {
    # Handle special cd cases: cd - and cd -N
    if [ $# -eq 1 ] && [[ "$1" =~ ^-.* ]]; then
        if [ "$1" = "-" ] || [ "$1" -lt 0 ] 2>/dev/null; then
            cd "$1"
            return 0
        fi
    fi

    # Direct directory path
    if [ $# -eq 1 ]; then
        # Let cd handle ~ expansion
        if [ -d "$1" ]; then
            cd "$1"
            consult add-recent-dir "$(pwd)"
            return 0
        fi
    fi

    # Entry list: recent directories with advanced fzf patterns
    local query="${*}"

    consult list-recent-dirs |
        fzf --ansi --cycle -e \
            --query="$query" \
            --prompt='Recent Dirs> ' \
            --header='ENTER: cd | TAB: explore' \
            --bind='enter:become(echo "cd:{}")' \
            --bind='tab:become(echo "explore:{}")' \
            --preview='ls -la --color=always {}' \
            --preview-window='up:40%' | {
        read result
        local action="${result%%:*}"
        local dir="${result#*:}"

        # Remove any surrounding quotes that fzf might have added
        dir="${dir#\'}"
        dir="${dir%\'}"

        case "$action" in
        cd)
            if [[ -n "$dir" && -d "$dir" ]]; then
                cd "$dir"
                consult add-recent-dir "$(pwd)"
            fi
            ;;
        explore)
            if [[ -n "$dir" && -d "$dir" ]]; then
                cbd "$dir"
            fi
            ;;
        esac
    }
}

# Entry list: saved projects
cpj() {
    consult list-projects |
        fzf --ansi --cycle -e \
            --prompt='Project> ' \
            --delimiter=':' \
            --with-nth=2 \
            --header='ENTER: cd | TAB: explore' \
            --bind='enter:become(echo "cd:{}")' \
            --bind='tab:become(echo "explore:{}")' \
            --preview='ls -la --color=always $(echo {} | cut -d: -f2)' \
            --preview-window='up:40%' | {
        read result

        if [[ -z "$result" ]]; then
            _handle_cancel
            return 0
        fi

        local action="${result%%:*}"
        local project_line="${result#*:}"
        local project_path="$(echo "$project_line" | cut -d: -f2)"

        # Remove any surrounding quotes that fzf might have added
        project_path="${project_path%\'}"
        project_path="${project_path#\'}"

        case "$action" in
        cd)
            if [[ -n "$project_path" && -d "$project_path" ]]; then
                cd "$project_path"
                consult add-recent-dir "$(pwd)"
            fi
            ;;
        explore)
            if [[ -n "$project_path" && -d "$project_path" ]]; then
                cbd "$project_path"
            fi
            ;;
        esac
    }
}

# Entry list: recent files
cr() {
    consult list-recent-files |
        fzf --ansi --cycle -e \
            --prompt='Recent Files> ' \
            --header='ENTER: open file' \
            --preview='bat --color=always --style=numbers --line-range=:100 {} 2>/dev/null || echo "Cannot preview"' \
            --preview-window='up:60%' | {
        read file

        if [[ -z "$file" ]]; then
            _handle_cancel
            return 0
        fi

        _openfile "$file"
        if [[ "$TERM_PROGRAM" != "vscode" ]]; then
            # VSCode use listener to add recent files
            consult add-recent-file "$file"
        fi
    }
}

# Browse directory with recursive exploration capability.
# This activates dir env.
cbd() {
    local current_dir="${1:-$(pwd)}"
    local show_dot_files=false

    while true; do
        # Use a temporary file to communicate results from the subshell
        local temp_file=$(mktemp)

        # Determine ls command and skip patterns based on show_dot_files flag
        local ls_cmd=("ls" "--color=always" "$current_dir")
        local skip_patterns=(".git")

        if [[ "$show_dot_files" == true ]]; then
            ls_cmd=("ls" "-a" "--color=always" "$current_dir")
            skip_patterns=("." ".." ".DS_Store")
        fi

        # Generate list with colorized basenames and full paths for fzf
        ("${ls_cmd[@]}" | sort |
            while IFS= read -r item; do
                # Strip ANSI codes for comparison
                local clean_item=$(echo "$item" | sed 's/\x1b\[[0-9;]*m//g')

                # Skip specific items based on dot files setting
                local should_skip=false
                for pattern in "${skip_patterns[@]}"; do
                    if [[ "$clean_item" == "$pattern" ]]; then
                        should_skip=true
                        break
                    fi
                done

                if [[ "$should_skip" == false ]]; then
                    echo -e "$item\t$current_dir/$clean_item"
                fi
            done) |
            fzf --ansi --cycle -e \
                --prompt="Browse $current_dir> " \
                --header='ENTER: cd (dir) or open (file) | TAB: explore dir | C-g: grep | C-f: find files | C-u: go up | C-h: '"$([[ "$show_dot_files" == true ]] && echo "hide dot files" || echo "show dot files")"' | C-a: add to projects | C-o: open dir' \
                --delimiter='\t' \
                --with-nth=1 \
                --bind='enter:become(echo "select:{2}")' \
                --bind='tab:become(echo "explore:{2}")' \
                --bind='ctrl-g:become(echo "grep:")' \
                --bind='ctrl-f:become(echo "find:")' \
                --bind='ctrl-u:become(echo "up:")' \
                --bind='ctrl-h:become(echo "toggle_dotfiles:")' \
                --bind='ctrl-a:become(echo "add_project:")' \
                --bind='ctrl-o:become(echo "open_dir:")' \
                --preview='if [[ -d {2} ]]; then ls -la --color=always {2}; else bat --color=always --style=numbers --line-range=:100 {2} 2>/dev/null || echo "Cannot preview"; fi' \
                --preview-window='up:50%' | {
            read result
            echo "$result" >"$temp_file"
        }

        # Read the result from the temporary file
        local result=$(cat "$temp_file")
        rm -f "$temp_file"

        # If no selection was made, break
        if [[ -z "$result" ]]; then
            _handle_cancel
            break
        fi

        # Parse the result to determine action and target
        local action="${result%%:*}"
        local target="${result#*:}"

        # Remove any surrounding quotes that fzf might have added
        target="${target#\'}"
        target="${target%\'}"

        case "$action" in
        up)
            if [[ "$current_dir" == "/" ]]; then
                # echo "Already in filesystem root"
                continue
            fi
            current_dir="$(dirname "$current_dir")"
            ;;
        select)
            if [[ -n "$target" ]]; then
                if [[ -d "$target" ]]; then
                    # For directories, cd to it
                    cd "$target"
                    consult add-recent-dir "$(pwd)"
                    return 0
                elif [[ -f "$target" ]]; then
                    # For files, open it
                    _openfile "$target"
                    if [[ "$TERM_PROGRAM" != "vscode" ]]; then
                        # VSCode use listener to add recent files
                        consult add-recent-file "$target"
                    fi
                    return 0
                fi
            fi
            ;;
        explore)
            if [[ -n "$target" && -d "$target" ]]; then
                current_dir="$target"
            fi
            ;;
        grep)
            cg "$current_dir"
            return $?
            ;;
        find)
            cf "$current_dir"
            return $?
            ;;
        toggle_dotfiles)
            # Toggle the dot files visibility
            if [[ "$show_dot_files" == true ]]; then
                show_dot_files=false
            else
                show_dot_files=true
            fi
            # Continue the loop to refresh the display
            continue
            ;;
        add_project)
            # Get the default project name from directory name
            local default_name="$(basename "$current_dir")"
            echo "Adding project: $current_dir"
            printf "Enter alias (default: %s): " "$default_name"
            read -r alias

            # Use default if no alias provided
            if [[ -z "$alias" ]]; then
                alias="$default_name"
            fi

            # Add the project using consult
            consult add-project "$current_dir" --alias "$alias"

            # Continue browsing after adding
            continue
            ;;
        open_dir)
            _opendir "$current_dir"
            return $?
            ;;
        esac
    done
}

# Interactive grep under a directory
cg() {
    local dir="${1:-$(pwd)}"

    RG_PREFIX="rg --column --line-number --no-heading --color=always --smart-case"

    fzf --ansi --cycle --disabled -e \
        --bind "start:reload:$RG_PREFIX {q} '$dir'" \
        --bind "change:reload:sleep 0.3; $RG_PREFIX {q} '$dir' || true" \
        --bind 'ctrl-t:transform:[[ ! $FZF_PROMPT =~ ripgrep ]] &&
      echo "rebind(change)+change-prompt(1. ripgrep> )+disable-search" ||
      echo "unbind(change)+change-prompt(2. fzf> )+enable-search"' \
        --color 'hl:-1:underline,hl+:-1:underline:reverse' \
        --prompt 'ripgrep> ' \
        --delimiter : \
        --header 'C-t: Switch ripgrep/fzf modes' \
        --preview 'bat --color=always {1} --highlight-line {2}' \
        --preview-window 'up:60%,border-bottom,+{2}+3/3,~3' | {
        read result

        if [[ -z "$result" ]]; then
            _handle_cancel
            return 0
        fi

        local file line column
        file=$(echo "$result" | cut -d: -f1)
        line=$(echo "$result" | cut -d: -f2)
        column=$(echo "$result" | cut -d: -f3)
        if [[ -n "$file" && -n "$line" ]]; then
            _openfile "$file" "$line" "$column"
            if [[ "$TERM_PROGRAM" != "vscode" ]]; then
                # VSCode use listener to add recent files
                consult add-recent-file "$file"
            fi
        fi
    }
}

# Find files in directory with cached files prioritized
cf() {
    local dir="${1:-$(pwd)}"
    consult list-dir-files "$dir" |
        fzf --ansi --cycle -e \
            --delimiter='\t' \
            --with-nth=1 \
            --prompt="Find in $dir> " \
            --header='ENTER: open' \
            --preview='bat --color=always --style=numbers --line-range=:100 {2} 2>/dev/null || echo "Cannot preview"' \
            --preview-window='up:60%' | {
        read result

        if [[ -z "$result" ]]; then
            _handle_cancel
            return 0
        fi

        file=$(echo "$result" | cut -f2)
        if [[ -n "$file" ]]; then
            _openfile "$file"
            if [[ "$TERM_PROGRAM" != "vscode" ]]; then
                # VSCode use listener to add recent files
                consult add-recent-file "$file"
            fi
        fi
    }
}

function _openfile() {
    local file="$1"
    local line="$2"
    local column="$3"

    if [[ "$TERM_PROGRAM" == "vscode" ]]; then
        if [[ -z "$CF_VSCODE_CANARY_FILE" ]]; then
            if [[ -n "$line" && -n "$column" ]]; then
                code -g "$file:$line:$column" </dev/tty
                return
            elif [[ -n "$line" ]]; then
                code -g "$file:$line" </dev/tty
                return
            else
                code -g "$file" </dev/tty
                return
            fi
        else
            if [[ -n "$line" && -n "$column" ]]; then
                echo "OPENFILE:$file:$line:$column" >$CF_VSCODE_CANARY_FILE
                return
            elif [[ -n "$line" ]]; then
                echo "OPENFILE:$file:$line" >$CF_VSCODE_CANARY_FILE
                return
            else
                echo "OPENFILE:$file" >$CF_VSCODE_CANARY_FILE
                return
            fi
        fi
    fi

    local editor="${EDITOR:-vim}"
    if [[ "$editor" == "vim" || "$editor" == "nvim" ]]; then
        if [[ -n "$line" && -n "$column" ]]; then
            "$editor" "+call cursor(${line}, ${column})" "$file" </dev/tty
            return
        elif [[ -n "$line" ]]; then
            "$editor" "+$line" "$file" </dev/tty
            return
        else
            "$editor" "$file" </dev/tty
            return
        fi
    fi

    "$editor" "$file" </dev/tty
}

function _handle_cancel() {
    if [[ "$TERM_PROGRAM" == "vscode" && -n "$CF_VSCODE_CANARY_FILE" ]]; then
        echo "CANCELLED" >$CF_VSCODE_CANARY_FILE
    fi
}

function _opendir() {
    if [[ "$TERM_PROGRAM" == "vscode" ]]; then
        if [[ "$CF_VSCODE_CANARY_FILE" ]]; then
            echo "OPENDIR:$1" >$CF_VSCODE_CANARY_FILE
        else
            code -a "$1" </dev/tty
        fi
    fi
}

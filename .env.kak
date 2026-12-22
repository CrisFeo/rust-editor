set global makecmd './tools/check'
set global make_error_pattern ' +--> ([^:]+):(\d+):(\d+)$'

map global user m ":make<ret>" -docstring "check project"

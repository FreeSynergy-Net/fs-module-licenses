# fs-format-fsf

The frontend file, format `fsf/1`: a bounded reader of its header (`format`, `name`, `title`, `engine`, `extends`, `style`) with closed keys. The body (every table after the header keys) stays with the forms reader; here it is only checked to be TOML inside a bound. `start` is not here: the program file (`fsp/1`) says which frontend starts. Written with AI help (Claude Sonnet 5.5).

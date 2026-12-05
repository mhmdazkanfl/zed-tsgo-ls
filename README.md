# TypeScript 7 language server for Zed

Use the TypeScript 7 language server in Zed to edit TypeScript, TSX, JavaScript, and JSX files.

## Installation

1. Install Rust with `rustup`, then clone this repository. Zed needs Rust to build the extension.
2. Open Zed and run `zed: install dev extension`. Select the folder that contains `extension.toml`. [Zed’s guide to installing a dev extension](https://zed.dev/docs/extensions/developing-extensions#developing-an-extension-locally)
3. Run `zed: open settings file` from the command palette and merge these `languages` entries into your `settings.json` to enable `tsgo-ls`. The `JavaScript` entry also covers `.jsx` files.

   ```json
   {
     "languages": {
       "TypeScript": {
         "language_servers": ["tsgo-ls", "!vtsls", "!typescript-language-server", "..."]
       },
       "TSX": {
         "language_servers": ["tsgo-ls", "!vtsls", "!typescript-language-server", "..."]
       },
       "JavaScript": {
         "language_servers": ["tsgo-ls", "!vtsls", "!typescript-language-server", "..."]
       }
     }
   }
   ```

   The `!` entries disable Zed’s other TypeScript servers, and `"..."` includes the other available language servers. [Zed’s guide to choosing language servers](https://zed.dev/docs/configuring-languages#choosing-language-servers)

Zed uses `tsgo-ls` as the name for both the extension and the language server.

## Configuration

### Initialization options

Put these options under `lsp.tsgo-ls.initialization_options` in your Zed `settings.json` or your project’s `.zed/settings.json`. Set the options you want to change and leave the rest at their defaults. After editing your settings, run `editor: restart language server` from the command palette.

See the [complete Zed settings example](#example-zed-settings) for where to put these options.

All options are optional. `runExternalCode` and `trackFlakyDiagnostics` require TypeScript 7.1 or later.

#### `disablePushDiagnostics`

Controls whether TypeScript automatically sends Zed its diagnostics, such as errors and warnings.

- **Default**: `false` in both the extension and TypeScript.
- **Possible values**: `false` sends diagnostics automatically. `true` turns off automatic sending.

**Note** Zed can still ask TypeScript to check open files when this is `true`.

Look for errors and warnings in the editor or the project diagnostics view. To see how Zed got them, run `dev: open language server logs`, select `tsgo-ls`, and turn on **RPC Messages**. `textDocument/publishDiagnostics` means TypeScript sent the results. `textDocument/diagnostic` means Zed asked for them.

#### `codeLensShowLocationsCommandName`

Sets the command Zed runs when you click a reference or implementation count above a declaration. These counts are called code lenses.

- **Default**: `"editor.action.showReferences"` from the extension. TypeScript itself has no default command.
- **Possible values**: Any JSON string. Zed can open results with `"editor.action.showReferences"`, `"editor.action.goToLocations"`, or `"editor.action.peekLocations"`.

**Note** TypeScript adds the command when it finds at least one result. It passes the file’s URI, the position of the code lens, and the list of results to the command.

Set `code_lens` to `"on"` in Zed. Click a count above a declaration to open the results.

#### `userPreferences`

Supplies settings for things like formatting, autocomplete, automatic imports, inlay hints, and code lenses when the editor cannot send its settings separately.

- **Default**: The extension leaves this unset. If the editor cannot send its settings separately and supplies no preferences here, TypeScript uses its built-in defaults.
- **Possible values**: `null` or a JSON object, including `{}`. See which settings and values your TypeScript version accepts. [TypeScript 7.1 settings](https://github.com/microsoft/TypeScript/blob/db0cce35250e173f9b5d98568ecab69bfa73f9f4/tools/userPreferences.schema.json), [TypeScript 7.0 settings](https://github.com/microsoft/TypeScript/blob/release-7.0/tsc/internal/ls/lsutil/userpreferences.go#L37)

**Note** Zed sends its settings separately through `workspace/configuration`, so TypeScript skips this startup option.

In Zed, put settings that apply to both TypeScript and JavaScript in the `"js/ts"` section under `lsp.tsgo-ls.settings`. To see this in action, add `"preferences": { "quoteStyle": "single" }` there and accept an autocomplete suggestion that adds an import. The import uses single quotes.

#### `enableTelemetry`

Controls whether TypeScript sends Zed information about its performance and failed requests.

- **Default**: `false` in both the extension and TypeScript.
- **Possible values**: `false` turns off these messages. `true` lets TypeScript send them.

To see these messages, open Zed’s language server logs, select `tsgo-ls`, and turn on **RPC Messages**. Look for `telemetry/event`.

#### `logVerbosity`

Sets the log level TypeScript starts with. The level controls how much detail appears in the logs.

- **Default**: `3` (info) in both the extension and TypeScript.
- **Possible values**: `0` (off), `1` (trace), `2` (debug), `3` (info), `4` (warnings and errors), or `5` (errors only).

Run `dev: open language server logs`, select `tsgo-ls`, and choose **Server Logs** to see the messages for that level.

#### `runExternalCode`

Lets TypeScript run plugins called content mappers. These plugins help TypeScript understand code in other file types.

- **Default**: `true` from the extension. TypeScript itself defaults to `false`.
- **Possible values**: `false` blocks content mappers from running. `true` lets TypeScript run them as separate processes.

**Note** Use `true` only in workspaces where you trust the mapper packages. The project must set up a mapper for the file types you want TypeScript to handle.

Open a file that uses a mapper in Zed. Hover over a TypeScript variable or function to see its type.

#### `trackFlakyDiagnostics`

Checks whether errors or warnings change after TypeScript generates output. TypeScript checks the file, generates output without saving it, then checks the file again.

- **Default**: `0` (off) in both the extension and TypeScript.
- **Possible values**: `0` skips the check. `1` logs any differences. `2` logs any differences and makes the request fail if it finds one.

**Note** This can make file checks slower.

Look for differences in **Server Logs** for `tsgo-ls`. If the check finds a difference with `2`, **RPC Messages** also shows an error for the `textDocument/diagnostic` request.

### Workspace configuration

Put workspace settings under `lsp.tsgo-ls.settings` in your Zed `settings.json` or your project’s `.zed/settings.json`. Zed sends them to TypeScript through `workspace/configuration` and sends updates when you change your settings.

See [EditorItem](#editoritem), [LanguageItem](#languageitem), or the [complete Zed settings example](#example-zed-settings).

TypeScript applies `editor` first, then `javascript`, `typescript`, and `js/ts`. If groups set the same preference, the last one wins. TypeScript uses the combined settings for both languages.

To see inlay hints, turn on `inlay_hints.enabled` in Zed. To see code lens counts, set `code_lens` to `"on"`. To try the formatting options, choose the TypeScript language server as the formatter.

#### EditorItem

The `editor` group sets the starting preferences. Put these flat keys directly inside `lsp.tsgo-ls.settings.editor`.

- **Default**: The extension turns on the inlay hints and code lenses listed below. TypeScript supplies the other defaults.
- **Possible values**: An object with any of the flat keys below, or `null` to use the server’s defaults for this group.

##### `allowRenameOfImportPath`

Lets TypeScript rename a file when you run Rename on a supported import path.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` allows renaming from the import path. `false` blocks that kind of rename.

**Note** Renaming a symbol and renaming the file in Zed’s project panel are separate actions.

In Zed, try Rename on a local module path inside an import statement.

##### `allowTextChangesInNewFiles`

Accepts a preference about whether a language service edit may create a file.

- **Default**: Unset in TypeScript.
- **Possible values**: `true` allows new files in the preference. `false` disallows them in the preference.

In Zed, code actions and refactors behave the same with either value. The server stores this preference for compatibility.

##### `autoClosingTags`

Controls whether TypeScript returns a closing JSX tag through its VS Code auto-insert request.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` lets TypeScript return a closing tag. `false` turns off this response.

In Zed, type `>` in TSX or JSX to see the editor’s own tag-closing behavior. The TypeScript option controls the VS Code request.

##### `autoImportEntrypointDirectorySearch`

Lets TypeScript also search package folders for more files it can suggest in imports.

- **Default**: Unset in TypeScript. Extra folder searching is off by default.
- **Possible values**: `true` searches package folders more broadly. `false` keeps the normal search, which still finds known deep imports.

Type a symbol from an installed package and check the auto-import results for suggestions from deeper paths.

##### `autoImportFileExcludePatterns`

Keeps matching files out of automatic import suggestions.

- **Default**: Unset in TypeScript. No extra files are excluded.
- **Possible values**: An array of glob strings. Use `[]` for an empty list.

Type the name of an export from a file that matches the pattern and check the autocomplete list.

##### `autoImportSpecifierExcludeRegexes`

Keeps matching import paths out of automatic import suggestions.

- **Default**: Unset in TypeScript. No extra paths are excluded.
- **Possible values**: An array of regular expression strings. Use `[]` for an empty list.

Type an exported name and check whether Zed offers an import from a path that matches one of the expressions.

##### `automaticTypeAcquisitionEnabled`

Controls whether TypeScript can fetch type definitions for JavaScript projects.

- **Default**: Unset in TypeScript. The server can fetch types when the project calls for them.
- **Possible values**: `true` allows automatic downloads. `false` turns them off.

**Note** A value here takes priority over `disableAutomaticTypeAcquisition`.

In a JavaScript project with an untyped package, watch for package types to appear in hover text or autocomplete.

##### `baseIndentSize`

Sets the starting indentation, measured in spaces, for code TypeScript formats.

- **Default**: `0` in TypeScript.
- **Possible values**: An integer. Use `0` for the normal left margin.

Format a TypeScript file and check where top-level code starts.

##### `completeJSDocs`

Offers a JSDoc comment template for a function.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` offers templates. `false` turns off these suggestions.

Type `/**` above a function and open autocomplete to look for the JSDoc template.

##### `convertTabsToSpaces`

Controls whether TypeScript uses spaces or tabs for indentation.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` uses spaces. `false` allows tabs.

**Note** A format request from Zed can override this value. In TypeScript 7.1 and later, `editor.insertSpaces` also sets it when `editor.convertTabsToSpaces` is missing.

Check the indentation in edits made by the TypeScript formatter.

##### `customConfigFileName`

Tells TypeScript to look for a different project config file before trying `tsconfig.json` or `jsconfig.json`.

- **Default**: Unset in TypeScript. It uses the usual config file names.
- **Possible values**: A file name such as `tsconfig.app.json`. Use a name without any folder path.

Open a file covered by the custom config and check whether the editor shows errors based on that config.

##### `disableAutomaticTypeAcquisition`

Uses the older switch for turning off automatic downloads of type definitions.

- **Default**: Unset in TypeScript. The server can fetch types when the project calls for them.
- **Possible values**: `true` turns off downloads. `false` allows them.

**Note** `automaticTypeAcquisitionEnabled` takes priority when you set it.

In a JavaScript project, check whether installed packages pick up downloaded types in hover text or autocomplete.

##### `disableLineTextInReferences`

Accepts the older preference for leaving the line of source text out of a reference result.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` requests results without the line text. `false` requests the text.

Zed builds the Find All References view from file locations and reads the text from the files, so both values display the same way.

##### `disableSuggestions`

Accepts a preference for turning off suggestion diagnostics.

- **Default**: Unset in TypeScript.
- **Possible values**: `true` requests that suggestion diagnostics be off. `false` requests that they be on.

In Zed, diagnostics and autocomplete behave the same with either value. The server stores this preference for compatibility.

##### `displayPartsForJSDoc`

Accepts the older preference for returning JSDoc as separate display parts.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` requests separate parts. `false` requests plain text.

Zed gets rendered documentation in completions and hover popups. Both values display the same way.

##### `excludeLibrarySymbolsInNavTo`

Filters library declaration symbols out of the project symbol search.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` filters out library symbols. `false` includes eligible library symbols.

Run Go to Symbol in Project in Zed and search for a symbol from a library declaration.

##### `formatEnabled`

Turns TypeScript’s formatter on or off.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` lets TypeScript format files. `false` turns off its formatter.

With TypeScript selected as the formatter in Zed, format a document or a selection.

##### `generateReturnInDocTemplate`

Controls whether a generated JSDoc template includes an `@returns` line for a function that returns a value.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` adds the line when the function returns a value. `false` leaves it out.

Accept a JSDoc template above a function that returns a value and check for `@returns`.

##### `implementationsCodeLensEnabled`

Shows how many implementations TypeScript found for an interface, abstract declaration, or eligible method.

- **Default**: `true` from the extension.
- **Possible values**: `true` shows implementation counts. `false` hides them.

Look above an interface that a class implements for the implementation count.

##### `implementationsCodeLensShowOnAllClassMethods`

Adds implementation counts above non-private class methods, including methods that already have a body.

- **Default**: `true` from the extension.
- **Possible values**: `true` adds counts to non-private class methods. `false` keeps counts for methods that qualify on their own, such as abstract methods.

**Note** `implementationsCodeLensEnabled` must also be `true`.

Look above a method in a base class that a child class overrides.

##### `implementationsCodeLensShowOnInterfaceMethods`

Adds implementation counts above individual methods in an interface.

- **Default**: `true` from the extension.
- **Possible values**: `true` shows counts above interface methods. `false` hides those method counts.

**Note** `implementationsCodeLensEnabled` must also be `true`.

Look above `run()` in `interface Runner { run(): void }` when a class implements the interface.

##### `importModuleSpecifierEnding`

Controls how TypeScript writes the end of a path in an automatic import.

- **Default**: `"auto"` in TypeScript.
- **Possible values**: `"auto"` chooses from the file and project style. `"minimal"` shortens the path. `"index"` keeps `/index` when it names an index file. `"js"` uses a JavaScript file extension when applicable.

**Note** TypeScript follows module resolution rules when a path needs a file extension.

Accept an auto-import from a local `index.ts` file and compare the end of the import path.

##### `importModuleSpecifierPreference`

Controls the kind of path TypeScript chooses for an automatic import.

- **Default**: `"shortest"` in TypeScript.
- **Possible values**: `"shortest"` picks the shorter usable path. `"relative"` prefers a path starting with `./` or `../`. `"non-relative"` prefers an alias or package path. `"project-relative"` prefers relative imports within the same project and non-relative imports across project boundaries.

Accept an auto-import for a file that can be reached by a relative path and a path alias.

##### `includeAutomaticOptionalChainCompletions`

Offers property completions that change `.` to `?.` when the value may be `null` or `undefined`.

- **Default**: Unset in TypeScript. These completions are on by default.
- **Possible values**: `true` offers these completions. `false` turns off the `?.` completions.

Type `.` after a nullable value and pick a suggested member to see whether TypeScript inserts `?.`.

##### `includeCompletionsForImportStatements`

Offers complete import statements while you type an import.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` offers these suggestions. `false` turns them off.

Start typing an import such as `import write` and look for a suggestion that adds both the name and its source.

##### `includeCompletionsForModuleExports`

Offers exported symbols from other modules when you type an unqualified name.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` includes auto-import suggestions. `false` leaves them out.

Type the name of an export from another file and look for a completion that adds an import.

##### `includeCompletionsWithClassMemberSnippets`

Offers completions that fill in a whole class member, including its declaration.

- **Default**: Unset in TypeScript. These snippets are off by default.
- **Possible values**: `true` offers whole-member snippets. `false` leaves them out.

Start implementing an interface in a class and check whether accepting a method suggestion inserts the declaration.

##### `includeCompletionsWithObjectLiteralMethodSnippets`

Offers a method declaration when you complete a method name inside an object.

- **Default**: Unset in TypeScript. These snippets are off by default.
- **Possible values**: `true` offers the declaration as a completion. `false` leaves it out.

Create an object with a type that expects a method. Start typing the method name and check the suggested insert text.

##### `includeInlayEnumMemberValueHints`

Shows the value TypeScript gives an enum member when you leave its value out.

- **Default**: `true` from the extension.
- **Possible values**: `true` shows these hints. `false` hides them.

Look next to `Ready` in `enum Status { Ready }` for the value `0`.

##### `includeInlayFunctionLikeReturnTypeHints`

Shows a function’s return type when TypeScript can work it out from the code.

- **Default**: `true` from the extension.
- **Possible values**: `true` shows these hints. `false` hides them.

Look after the parameter list in `function count() { return 1 }` for `: number`.

##### `includeInlayFunctionParameterTypeHints`

Shows the type of a function parameter when TypeScript can work it out from how the function is used.

- **Default**: `true` from the extension.
- **Possible values**: `true` shows these hints. `false` hides them.

Look next to `n` in `[1, 2].map((n) => n * 2)` for `: number`.

##### `includeInlayParameterNameHints`

Shows parameter names next to arguments in function and constructor calls.

- **Default**: `"all"` from the extension.
- **Possible values**: `"none"` hides the hints. `"literals"` shows them for values written directly in the call, such as numbers and strings. `"all"` also shows them for other arguments, such as variables.

If `resize` takes `width` and `height`, look for `width:` and `height:` in `resize(10, 20)`.

##### `includeInlayParameterNameHintsWhenArgumentMatchesName`

Controls whether TypeScript shows a parameter name when the argument already has that name.

- **Default**: `true` from the extension.
- **Possible values**: `true` shows hints for matching names. `false` usually hides them.

**Note** Parameter name hints must be on. TypeScript can still label the first argument passed to a rest parameter when this is `false`.

With `includeInlayParameterNameHints` set to `"all"`, look for `width:` in `resize(width, 20)`.

##### `includeInlayPropertyDeclarationTypeHints`

Shows the type TypeScript works out for a class property whose type you leave out.

- **Default**: `true` from the extension.
- **Possible values**: `true` shows these hints. `false` hides them.

Look next to `count` in `class Counter { count = 0 }` for `: number`.

##### `includeInlayVariableTypeHints`

Shows the type TypeScript works out for a variable whose type you leave out.

- **Default**: `true` from the extension.
- **Possible values**: `true` shows these hints. `false` hides them.

If `count()` returns a number, look next to `total` in `const total = count()` for `: number`.

##### `includeInlayVariableTypeHintsWhenTypeMatchesName`

Controls whether TypeScript shows a type hint when the type and the variable or class property have the same name. Capitalization can differ.

- **Default**: `true` from the extension.
- **Possible values**: `true` shows these hints for matching names. `false` hides them.

**Note** The hints for variables or class properties must also be on.

If `getClient()` returns a `Client`, look next to `client` in `const client = getClient()` for `: Client`.

##### `indentMultiLineObjectLiteralBeginningOnBlankLine`

Controls indentation for a multiline object whose opening brace is on a new line.

- **Default**: Unset in TypeScript. It behaves like `false`.
- **Possible values**: `true` lets the containing statement add an indent. `false` leaves out that extra indent.

Format a multiline variable assignment with the opening `{` on the line after `=`.

##### `indentSize`

Sets the width of one level of indentation in spaces.

- **Default**: `4` in TypeScript.
- **Possible values**: A positive integer.

**Note** A format request from Zed can override this value. In TypeScript 7.1 and later, `editor.tabSize` also sets it when `editor.indentSize` is missing.

Check the indentation inside a function or block after formatting.

##### `indentStyle`

Tells TypeScript how to work out indentation.

- **Default**: `"smart"` in TypeScript.
- **Possible values**: `"none"` skips automatic indentation. `"block"` follows the previous line. `"smart"` uses the structure of the code.

**Note** TypeScript 7.0 also accepts `0` for `"none"`, `1` for `"block"`, and `2` for `"smart"`.

Look at how the TypeScript formatter indents a new line in a block or a list.

##### `indentSwitchCase`

Controls whether TypeScript indents `case` and `default` labels inside a `switch` block.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` indents the labels. `false` lines them up with `switch`.

Format a `switch` statement and compare the placement of its case labels.

##### `insertSpaceAfterCommaDelimiter`

Controls spacing after commas that separate items.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

Format `sum(1,2)` and check the space after the comma.

##### `insertSpaceAfterConstructor`

Controls the space between `constructor` and its opening parenthesis.

- **Default**: `false` in TypeScript.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

Format a class and look for `constructor ()` or `constructor()`.

##### `insertSpaceAfterFunctionKeywordForAnonymousFunctions`

Controls the space after `function` when the function has no name.

- **Default**: `false` in TypeScript.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

Format an anonymous function and look for `function ()` or `function()`.

##### `insertSpaceAfterKeywordsInControlFlowStatements`

Controls the space between a keyword such as `if`, `for`, or `while` and its opening parenthesis.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

Format an `if` statement and look for `if (ready)` or `if(ready)`.

##### `insertSpaceAfterOpeningAndBeforeClosingEmptyBraces`

Controls whether TypeScript puts a space between braces with nothing inside.

- **Default**: Unset in TypeScript. There is no explicit spacing preference.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

Format an empty function body and look for `{ }` or `{}`.

##### `insertSpaceAfterOpeningAndBeforeClosingJsxExpressionBraces`

Controls spaces inside braces around a JSX expression.

- **Default**: `false` in TypeScript.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

Format `<div>{value}</div>` in a TSX or JSX file and check the spaces around `value`.

##### `insertSpaceAfterOpeningAndBeforeClosingNonemptyBraces`

Controls spaces inside braces with content on the same line.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

Format `const data = {count: 1}` and check the spaces next to the braces.

##### `insertSpaceAfterOpeningAndBeforeClosingNonemptyBrackets`

Controls spaces inside square brackets with content.

- **Default**: `false` in TypeScript.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

Format `[1, 2]` and check the spaces next to `[` and `]`.

##### `insertSpaceAfterOpeningAndBeforeClosingNonemptyParenthesis`

Controls spaces inside parentheses with content.

- **Default**: `false` in TypeScript.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

Format `sum(1, 2)` and check the spaces next to `(` and `)`.

##### `insertSpaceAfterOpeningAndBeforeClosingTemplateStringBraces`

Controls spaces inside `${…}` in a template string.

- **Default**: `false` in TypeScript.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

Format the code and check the spaces inside a template string expression.

##### `insertSpaceAfterSemicolonInForStatements`

Controls spaces after the semicolons in a `for` loop header.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

Format `for (let i = 0;i < 3;i++)` and check the spaces after both semicolons.

##### `insertSpaceAfterTypeAssertion`

Controls the space after an angle-bracket type assertion.

- **Default**: Unset in TypeScript. It behaves like `false`.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

Format a `.ts` file and look for `<number> value` or `<number>value`.

##### `insertSpaceBeforeAndAfterBinaryOperators`

Controls spaces around operators such as `+` and `=`.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

Format `let total=left+right` and check the spaces around `=` and `+`.

##### `insertSpaceBeforeFunctionParenthesis`

Controls the space before a function declaration’s opening parenthesis.

- **Default**: `false` in TypeScript.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

Format a named function and look for `function run ()` or `function run()`.

##### `insertSpaceBeforeTypeAnnotation`

Controls the space before the colon in a type annotation.

- **Default**: Unset in TypeScript. It behaves like `false`.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

Format a TypeScript declaration and look for `count : number` or `count: number`.

##### `insertSpaces`

Sets whether TypeScript uses spaces when `editor.convertTabsToSpaces` is missing.

- **Default**: Unset by the extension. TypeScript uses spaces by default.
- **Possible values**: `true` uses spaces. `false` allows tabs.

**Note** This is an `editor` setting in TypeScript 7.1 and later. A format request from Zed can override it.

Check indentation in edits TypeScript makes in the editor.

##### `jsxAttributeCompletionStyle`

Controls what TypeScript puts after a completed JSX attribute name.

- **Default**: Unset in TypeScript. Use `"auto"` to have it choose quotes or braces.
- **Possible values**: `"auto"` chooses based on the attribute type. `"braces"` uses `={}`. `"none"` inserts only the attribute name.

Accept an attribute suggestion in a TSX or JSX tag and check what appears after its name.

##### `lazyConfiguredProjectsFromExternalProject`

Accepts the older preference to delay loading configured projects added by an editor as external projects.

- **Default**: Unset in TypeScript.
- **Possible values**: `true` requests delayed loading. `false` requests immediate loading.

Zed opens files through the language server’s normal project flow, which works the same with either value.

##### `locale`

Sets the language of messages TypeScript translates.

- **Default**: Unset in TypeScript. It uses the locale from the client at startup.
- **Possible values**: A locale tag such as `"en"` or `"ja"`, or `"auto"` to use the startup locale.

**Note** Requires TypeScript 7.1 or later. TypeScript falls back to English when it has no translation for a message.

Trigger a TypeScript error in the editor and read the message.

##### `maximumHoverLength`

Limits the length of the type or signature shown when you hover over code.

- **Default**: `500` characters in TypeScript.
- **Possible values**: A positive integer. A value of `0` or less uses `500`.

Hover over a value with a long type and check where the displayed type cuts off.

##### `newLineCharacter`

Sets the line ending in text TypeScript inserts.

- **Default**: `"\n"` in TypeScript.
- **Possible values**: A JSON string. Common values are `"\n"` for LF and `"\r\n"` for CRLF.

Check a line that TypeScript adds when formatting code or adding an import.

##### `organizeImportsAccentCollation`

Controls whether import sorting treats accented and unaccented letters as different.

- **Default**: `true` in TypeScript when using Unicode collation.
- **Possible values**: `true` distinguishes accents. `false` treats accented and unaccented forms alike.

**Note** Applies to Unicode sorting, selected through `organizeImportsCollation` or a natural sort preset.

Run Organize Imports on names that differ only by an accent.

##### `organizeImportsCaseFirst`

Controls whether uppercase or lowercase names come first when sorting imports.

- **Default**: `"default"` in TypeScript. There is no extra case priority.
- **Possible values**: `"default"` keeps the normal order. `"lower"` puts lowercase first. `"upper"` puts uppercase first.

**Note** Applies to Unicode sorting when case matters.

Run Organize Imports on names such as `alpha` and `Alpha`.

##### `organizeImportsCollation`

Chooses the kind of comparison TypeScript uses when sorting imports.

- **Default**: `"ordinal"` in TypeScript.
- **Possible values**: `"ordinal"` compares character values. `"unicode"` uses natural sorting with settings for accents, case, and numbers.

**Note** An explicit `organizeImportsSort` preset takes priority.

Run Organize Imports on names with accents or numbers and compare their order.

##### `organizeImportsIgnoreCase`

Controls whether letter case matters when TypeScript sorts imports.

- **Default**: Unset in TypeScript. It tries to detect the style from existing imports.
- **Possible values**: `true` ignores case. `false` distinguishes uppercase from lowercase.

**Note** An explicit `organizeImportsSort` preset takes priority.

Run Organize Imports on a mix of uppercase and lowercase names.

##### `organizeImportsLocale`

Accepts the older locale setting for sorting imports.

- **Default**: Unset in the server settings. The older setting uses `"en"` as its default.
- **Possible values**: A locale string such as `"en"` or `"sv"`.

Organize Imports produces the same order in Zed for either locale. TypeScript uses the same sorting rules across locales.

##### `organizeImportsNumericCollation`

Controls whether TypeScript sorts digits in import names as numbers.

- **Default**: `false` in TypeScript.
- **Possible values**: `true` compares number values. `false` compares digits as text.

**Note** Applies to Unicode sorting, selected through `organizeImportsCollation` or a natural sort preset.

Run Organize Imports on names such as `item2` and `item10`. With `true`, `item2` comes first.

##### `organizeImportsSort`

Chooses a preset for the order of imports.

- **Default**: `"auto"` in TypeScript.
- **Possible values**: `"auto"` tries to follow the existing order. `"ordinal"` compares character values and keeps case. `"ordinalIgnoreCase"` ignores case. `"natural"` uses Unicode sorting and keeps case. `"naturalIgnoreCase"` uses Unicode sorting and ignores case.

**Note** An explicit preset takes priority over `organizeImportsCollation` and `organizeImportsIgnoreCase`.

Run Organize Imports on a file with a mix of uppercase, lowercase, and accented names.

##### `organizeImportsTypeOrder`

Controls where named type-only imports go in a list of named imports.

- **Default**: `"auto"` in TypeScript. It tries to detect the existing order and uses `"last"` as a fallback.
- **Possible values**: `"auto"` detects the order. `"first"` puts types first. `"last"` puts them last. `"inline"` sorts types and values together by name.

Run Organize Imports on a statement such as `import { value, type Item } from "./items"`.

##### `placeOpenBraceOnNewLineForControlBlocks`

Sets whether the opening brace of a multiline control block starts on its own line.

- **Default**: `false` in TypeScript.
- **Possible values**: `true` moves the brace to a new line. `false` keeps it on the same line.

Format a multiline `if` or `for` block and check where its opening brace goes.

##### `placeOpenBraceOnNewLineForFunctions`

Sets whether the opening brace of a multiline function body starts on its own line.

- **Default**: `false` in TypeScript.
- **Possible values**: `true` moves the brace to a new line. `false` keeps it on the same line.

Format a multiline function and check where its opening brace goes.

##### `preferGoToSourceDefinition`

Makes Go to Definition look for implementation source when it is available.

- **Default**: `false` in TypeScript.
- **Possible values**: `true` asks for the source. `false` uses the normal definition lookup.

Run Go to Definition on a package symbol that has both a declaration file and available source.

##### `preferTypeOnlyAutoImports`

Prefers `import type` when TypeScript adds an import for a name used only as a type.

- **Default**: Unset in TypeScript. The extra preference is off by default.
- **Possible values**: `true` prefers type-only imports. `false` uses the normal rules.

**Note** Compiler options such as `verbatimModuleSyntax` can still require a type-only import.

Accept an auto-import while typing a type annotation and look for `import type` or a `type` marker in the import.

##### `providePrefixAndSuffixTextForRename`

Lets TypeScript add aliases during a rename to preserve a public or property name.

- **Default**: Unset in TypeScript. Rename aliases are allowed by default.
- **Possible values**: `true` permits aliases in rename edits. `false` turns off that behavior.

Rename a local value used as an object shorthand property and check whether TypeScript keeps the original property name.

##### `provideRefactorNotApplicableReason`

Accepts a preference for explaining why a refactor is unavailable.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` requests an explanation. `false` turns off the preference.

In Zed, the refactor menu behaves the same with either value. The server stores this preference for compatibility.

##### `quotePreference`

Controls the kind of quotes TypeScript uses when it writes an import or other string in an edit.

- **Default**: Unset in TypeScript. It uses the file’s style when it can detect it.
- **Possible values**: `"auto"` follows the file’s style. `"double"` uses double quotes. `"single"` uses single quotes.

Accept a completion that adds an import and check the quotes around its path.

##### `referencesCodeLensEnabled`

Shows how many places refer to declarations such as classes, interfaces, and exported functions.

- **Default**: `true` from the extension.
- **Possible values**: `true` shows reference counts. `false` hides them.

Look above an exported function that is called elsewhere for its reference count.

##### `referencesCodeLensShowOnAllFunctions`

Adds reference counts above function declarations that have no `export` keyword.

- **Default**: `true` from the extension.
- **Possible values**: `true` includes local functions. `false` limits counts on function declarations to exported functions.

**Note** `referencesCodeLensEnabled` must also be `true`.

Look above a local helper function that is called elsewhere in the same file.

##### `reportStyleChecksAsWarnings`

Shows certain style-related TypeScript errors as warnings.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` reports those checks as warnings. `false` keeps their original severity.

In a project with `noUnusedLocals` on, check whether an unused local appears as a warning or an error in the editor or project diagnostics view.

##### `semicolons`

Controls whether the formatter adds or removes semicolons where TypeScript permits.

- **Default**: `"ignore"` in TypeScript.
- **Possible values**: `"ignore"` keeps the existing style. `"insert"` adds semicolons. `"remove"` removes optional semicolons.

Format a file with a mix of statements with and without a trailing semicolon.

##### `tabSize`

Tells TypeScript how many columns a tab takes up when it works out indentation.

- **Default**: `4` in TypeScript.
- **Possible values**: A positive integer.

**Note** A format request from Zed can override this value. In TypeScript 7.1 and later, `editor.tabSize` also sets `indentSize` when `editor.indentSize` is missing.

Check how formatted lines line up in a file that uses tabs.

##### `trimTrailingWhitespace`

Controls whether TypeScript removes spaces and tabs at the ends of lines it formats.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` removes trailing whitespace. `false` keeps it.

**Note** A format request from Zed can override this value.

Format a line with spaces after the last character and check the end of the line.

##### `validateEnabled`

Controls whether the language server checks files and reports diagnostics.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` enables diagnostics. `false` turns them off.

Introduce a type error and look for it in the editor or project diagnostics view.

##### `workspaceSymbolsScope`

Controls whether TypeScript searches all open projects or just the projects that contain the current file.

- **Default**: `"allOpenProjects"` in TypeScript.
- **Possible values**: `"allOpenProjects"` searches all open projects. `"currentProject"` narrows the search when the editor sends the current file with the request.

**Note** Requires TypeScript 7.1 or later.

Zed’s Go to Symbol in Project sends a query without the current file. In Zed, both values search the open projects.

#### LanguageItem

The `javascript`, `typescript`, and `js/ts` groups all use this shape. Each group accepts the [flat keys in EditorItem](#editoritem), except `insertSpaces`. You can put the same flat keys inside an `unstable` object. Within one group, TypeScript applies direct keys first, then `unstable`, then the nested settings below.

- **Default**: The extension leaves all three groups unset. The defaults below are the values in effect before these groups override them.
- **Possible values**: An object with flat or nested settings, or `null` to skip the group.

Use nested JSON objects for these paths. For example, `preferences.quoteStyle` means `quoteStyle` goes inside a `preferences` object.

##### `autoClosingTags.enabled`

Controls whether TypeScript returns a closing JSX tag through its VS Code auto-insert request.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` lets TypeScript return a closing tag. `false` turns off this response.

**Note** The flat key is [`autoClosingTags`](#autoclosingtags).

In Zed, type `>` in TSX or JSX to see the editor’s own tag-closing behavior. The TypeScript option controls the VS Code request.

##### `format.baseIndentSize`

Sets the starting indentation, measured in spaces, for code TypeScript formats.

- **Default**: `0` in TypeScript.
- **Possible values**: An integer. Use `0` for the normal left margin.

**Note** The flat key is [`baseIndentSize`](#baseindentsize).

Format a TypeScript file and check where top-level code starts.

##### `format.convertTabsToSpaces`

Controls whether TypeScript uses spaces or tabs for indentation.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` uses spaces. `false` allows tabs.

**Note** The flat key is [`convertTabsToSpaces`](#converttabstospaces). A format request from Zed can override this value.

Check the indentation in edits made by the TypeScript formatter.

##### `format.enabled`

Turns TypeScript’s formatter on or off.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` lets TypeScript format files. `false` turns off its formatter.

**Note** The flat key is [`formatEnabled`](#formatenabled). TypeScript also accepts `format.enable` when `format.enabled` is missing.

With TypeScript selected as the formatter in Zed, format a document or a selection.

##### `format.indentMultiLineObjectLiteralBeginningOnBlankLine`

Controls indentation for a multiline object whose opening brace is on a new line.

- **Default**: Unset in TypeScript. It behaves like `false`.
- **Possible values**: `true` lets the containing statement add an indent. `false` leaves out that extra indent.

**Note** The flat key is [`indentMultiLineObjectLiteralBeginningOnBlankLine`](#indentmultilineobjectliteralbeginningonblankline).

Format a multiline variable assignment with the opening `{` on the line after `=`.

##### `format.indentSize`

Sets the width of one level of indentation in spaces.

- **Default**: `4` in TypeScript.
- **Possible values**: A positive integer.

**Note** The flat key is [`indentSize`](#indentsize). A format request from Zed can override this value.

Check the indentation inside a function or block after formatting.

##### `format.indentStyle`

Tells TypeScript how to work out indentation.

- **Default**: `"smart"` in TypeScript.
- **Possible values**: `"none"` skips automatic indentation. `"block"` follows the previous line. `"smart"` uses the structure of the code.

**Note** The flat key is [`indentStyle`](#indentstyle). TypeScript 7.0 also accepts `0` for `"none"`, `1` for `"block"`, and `2` for `"smart"`.

Look at how the TypeScript formatter indents a new line in a block or a list.

##### `format.indentSwitchCase`

Controls whether TypeScript indents `case` and `default` labels inside a `switch` block.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` indents the labels. `false` lines them up with `switch`.

**Note** The flat key is [`indentSwitchCase`](#indentswitchcase).

Format a `switch` statement and compare the placement of its case labels.

##### `format.insertSpaceAfterCommaDelimiter`

Controls spacing after commas that separate items.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

**Note** The flat key is [`insertSpaceAfterCommaDelimiter`](#insertspaceaftercommadelimiter).

Format `sum(1,2)` and check the space after the comma.

##### `format.insertSpaceAfterConstructor`

Controls the space between `constructor` and its opening parenthesis.

- **Default**: `false` in TypeScript.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

**Note** The flat key is [`insertSpaceAfterConstructor`](#insertspaceafterconstructor).

Format a class and look for `constructor ()` or `constructor()`.

##### `format.insertSpaceAfterFunctionKeywordForAnonymousFunctions`

Controls the space after `function` when the function has no name.

- **Default**: `false` in TypeScript.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

**Note** The flat key is [`insertSpaceAfterFunctionKeywordForAnonymousFunctions`](#insertspaceafterfunctionkeywordforanonymousfunctions).

Format an anonymous function and look for `function ()` or `function()`.

##### `format.insertSpaceAfterKeywordsInControlFlowStatements`

Controls the space between a keyword such as `if`, `for`, or `while` and its opening parenthesis.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

**Note** The flat key is [`insertSpaceAfterKeywordsInControlFlowStatements`](#insertspaceafterkeywordsincontrolflowstatements).

Format an `if` statement and look for `if (ready)` or `if(ready)`.

##### `format.insertSpaceAfterOpeningAndBeforeClosingEmptyBraces`

Controls whether TypeScript puts a space between braces with nothing inside.

- **Default**: Unset in TypeScript. There is no explicit spacing preference.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

**Note** The flat key is [`insertSpaceAfterOpeningAndBeforeClosingEmptyBraces`](#insertspaceafteropeningandbeforeclosingemptybraces).

Format an empty function body and look for `{ }` or `{}`.

##### `format.insertSpaceAfterOpeningAndBeforeClosingJsxExpressionBraces`

Controls spaces inside braces around a JSX expression.

- **Default**: `false` in TypeScript.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

**Note** The flat key is [`insertSpaceAfterOpeningAndBeforeClosingJsxExpressionBraces`](#insertspaceafteropeningandbeforeclosingjsxexpressionbraces).

Format `<div>{value}</div>` in a TSX or JSX file and check the spaces around `value`.

##### `format.insertSpaceAfterOpeningAndBeforeClosingNonemptyBraces`

Controls spaces inside braces with content on the same line.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

**Note** The flat key is [`insertSpaceAfterOpeningAndBeforeClosingNonemptyBraces`](#insertspaceafteropeningandbeforeclosingnonemptybraces).

Format `const data = {count: 1}` and check the spaces next to the braces.

##### `format.insertSpaceAfterOpeningAndBeforeClosingNonemptyBrackets`

Controls spaces inside square brackets with content.

- **Default**: `false` in TypeScript.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

**Note** The flat key is [`insertSpaceAfterOpeningAndBeforeClosingNonemptyBrackets`](#insertspaceafteropeningandbeforeclosingnonemptybrackets).

Format `[1, 2]` and check the spaces next to `[` and `]`.

##### `format.insertSpaceAfterOpeningAndBeforeClosingNonemptyParenthesis`

Controls spaces inside parentheses with content.

- **Default**: `false` in TypeScript.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

**Note** The flat key is [`insertSpaceAfterOpeningAndBeforeClosingNonemptyParenthesis`](#insertspaceafteropeningandbeforeclosingnonemptyparenthesis).

Format `sum(1, 2)` and check the spaces next to `(` and `)`.

##### `format.insertSpaceAfterOpeningAndBeforeClosingTemplateStringBraces`

Controls spaces inside `${…}` in a template string.

- **Default**: `false` in TypeScript.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

**Note** The flat key is [`insertSpaceAfterOpeningAndBeforeClosingTemplateStringBraces`](#insertspaceafteropeningandbeforeclosingtemplatestringbraces).

Format the code and check the spaces inside a template string expression.

##### `format.insertSpaceAfterSemicolonInForStatements`

Controls spaces after the semicolons in a `for` loop header.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

**Note** The flat key is [`insertSpaceAfterSemicolonInForStatements`](#insertspaceaftersemicoloninforstatements).

Format `for (let i = 0;i < 3;i++)` and check the spaces after both semicolons.

##### `format.insertSpaceAfterTypeAssertion`

Controls the space after an angle-bracket type assertion.

- **Default**: Unset in TypeScript. It behaves like `false`.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

**Note** The flat key is [`insertSpaceAfterTypeAssertion`](#insertspaceaftertypeassertion).

Format a `.ts` file and look for `<number> value` or `<number>value`.

##### `format.insertSpaceBeforeAndAfterBinaryOperators`

Controls spaces around operators such as `+` and `=`.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

**Note** The flat key is [`insertSpaceBeforeAndAfterBinaryOperators`](#insertspacebeforeandafterbinaryoperators).

Format `let total=left+right` and check the spaces around `=` and `+`.

##### `format.insertSpaceBeforeFunctionParenthesis`

Controls the space before a function declaration’s opening parenthesis.

- **Default**: `false` in TypeScript.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

**Note** The flat key is [`insertSpaceBeforeFunctionParenthesis`](#insertspacebeforefunctionparenthesis).

Format a named function and look for `function run ()` or `function run()`.

##### `format.insertSpaceBeforeTypeAnnotation`

Controls the space before the colon in a type annotation.

- **Default**: Unset in TypeScript. It behaves like `false`.
- **Possible values**: `true` adds the spaces. `false` leaves them out.

**Note** The flat key is [`insertSpaceBeforeTypeAnnotation`](#insertspacebeforetypeannotation).

Format a TypeScript declaration and look for `count : number` or `count: number`.

##### `format.newLineCharacter`

Sets the line ending in text TypeScript inserts.

- **Default**: `"\n"` in TypeScript.
- **Possible values**: A JSON string. Common values are `"\n"` for LF and `"\r\n"` for CRLF.

**Note** The flat key is [`newLineCharacter`](#newlinecharacter).

Check a line that TypeScript adds when formatting code or adding an import.

##### `format.placeOpenBraceOnNewLineForControlBlocks`

Sets whether the opening brace of a multiline control block starts on its own line.

- **Default**: `false` in TypeScript.
- **Possible values**: `true` moves the brace to a new line. `false` keeps it on the same line.

**Note** The flat key is [`placeOpenBraceOnNewLineForControlBlocks`](#placeopenbraceonnewlineforcontrolblocks).

Format a multiline `if` or `for` block and check where its opening brace goes.

##### `format.placeOpenBraceOnNewLineForFunctions`

Sets whether the opening brace of a multiline function body starts on its own line.

- **Default**: `false` in TypeScript.
- **Possible values**: `true` moves the brace to a new line. `false` keeps it on the same line.

**Note** The flat key is [`placeOpenBraceOnNewLineForFunctions`](#placeopenbraceonnewlineforfunctions).

Format a multiline function and check where its opening brace goes.

##### `format.semicolons`

Controls whether the formatter adds or removes semicolons where TypeScript permits.

- **Default**: `"ignore"` in TypeScript.
- **Possible values**: `"ignore"` keeps the existing style. `"insert"` adds semicolons. `"remove"` removes optional semicolons.

**Note** The flat key is [`semicolons`](#semicolons).

Format a file with a mix of statements with and without a trailing semicolon.

##### `format.tabSize`

Tells TypeScript how many columns a tab takes up when it works out indentation.

- **Default**: `4` in TypeScript.
- **Possible values**: A positive integer.

**Note** The flat key is [`tabSize`](#tabsize). A format request from Zed can override this value.

Check how formatted lines line up in a file that uses tabs.

##### `format.trimTrailingWhitespace`

Controls whether TypeScript removes spaces and tabs at the ends of lines it formats.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` removes trailing whitespace. `false` keeps it.

**Note** The flat key is [`trimTrailingWhitespace`](#trimtrailingwhitespace). A format request from Zed can override this value.

Format a line with spaces after the last character and check the end of the line.

##### `implementationsCodeLens.enabled`

Shows how many implementations TypeScript found for an interface, abstract declaration, or eligible method.

- **Default**: `true` from the extension.
- **Possible values**: `true` shows implementation counts. `false` hides them.

**Note** The flat key is [`implementationsCodeLensEnabled`](#implementationscodelensenabled).

Look above an interface that a class implements for the implementation count.

##### `implementationsCodeLens.showOnAllClassMethods`

Adds implementation counts above non-private class methods, including methods that already have a body.

- **Default**: `true` from the extension.
- **Possible values**: `true` adds counts to non-private class methods. `false` keeps counts for methods that qualify on their own, such as abstract methods.

**Note** The flat key is [`implementationsCodeLensShowOnAllClassMethods`](#implementationscodelensshowonallclassmethods). `implementationsCodeLens.enabled` must also be `true`.

Look above a method in a base class that a child class overrides.

##### `implementationsCodeLens.showOnInterfaceMethods`

Adds implementation counts above individual methods in an interface.

- **Default**: `true` from the extension.
- **Possible values**: `true` shows counts above interface methods. `false` hides those method counts.

**Note** The flat key is [`implementationsCodeLensShowOnInterfaceMethods`](#implementationscodelensshowoninterfacemethods). `implementationsCodeLens.enabled` must also be `true`.

Look above `run()` in `interface Runner { run(): void }` when a class implements the interface.

##### `inlayHints.enumMemberValues.enabled`

Shows the value TypeScript gives an enum member when you leave its value out.

- **Default**: `true` from the extension.
- **Possible values**: `true` shows these hints. `false` hides them.

**Note** The flat key is [`includeInlayEnumMemberValueHints`](#includeinlayenummembervaluehints).

Look next to `Ready` in `enum Status { Ready }` for the value `0`.

##### `inlayHints.functionLikeReturnTypes.enabled`

Shows a function’s return type when TypeScript can work it out from the code.

- **Default**: `true` from the extension.
- **Possible values**: `true` shows these hints. `false` hides them.

**Note** The flat key is [`includeInlayFunctionLikeReturnTypeHints`](#includeinlayfunctionlikereturntypehints).

Look after the parameter list in `function count() { return 1 }` for `: number`.

##### `inlayHints.parameterNames.enabled`

Shows parameter names next to arguments in function and constructor calls.

- **Default**: `"all"` from the extension.
- **Possible values**: `"none"` hides the hints. `"literals"` shows them for values written directly in the call, such as numbers and strings. `"all"` also shows them for other arguments, such as variables.

**Note** The flat key is [`includeInlayParameterNameHints`](#includeinlayparameternamehints).

If `resize` takes `width` and `height`, look for `width:` and `height:` in `resize(10, 20)`.

##### `inlayHints.parameterNames.suppressWhenArgumentMatchesName`

Hides a parameter name hint when the argument already has the parameter’s name.

- **Default**: `false` with the extension defaults.
- **Possible values**: `true` usually hides matching hints. `false` shows them.

**Note** The flat key is [`includeInlayParameterNameHintsWhenArgumentMatchesName`](#includeinlayparameternamehintswhenargumentmatchesname). Parameter name hints must be on. TypeScript can still label the first argument passed to a rest parameter.

With `inlayHints.parameterNames.enabled` set to `"all"`, look for `width:` in `resize(width, 20)`.

##### `inlayHints.parameterTypes.enabled`

Shows the type of a function parameter when TypeScript can work it out from how the function is used.

- **Default**: `true` from the extension.
- **Possible values**: `true` shows these hints. `false` hides them.

**Note** The flat key is [`includeInlayFunctionParameterTypeHints`](#includeinlayfunctionparametertypehints).

Look next to `n` in `[1, 2].map((n) => n * 2)` for `: number`.

##### `inlayHints.propertyDeclarationTypes.enabled`

Shows the type TypeScript works out for a class property whose type you leave out.

- **Default**: `true` from the extension.
- **Possible values**: `true` shows these hints. `false` hides them.

**Note** The flat key is [`includeInlayPropertyDeclarationTypeHints`](#includeinlaypropertydeclarationtypehints).

Look next to `count` in `class Counter { count = 0 }` for `: number`.

##### `inlayHints.variableTypes.enabled`

Shows the type TypeScript works out for a variable whose type you leave out.

- **Default**: `true` from the extension.
- **Possible values**: `true` shows these hints. `false` hides them.

**Note** The flat key is [`includeInlayVariableTypeHints`](#includeinlayvariabletypehints).

If `count()` returns a number, look next to `total` in `const total = count()` for `: number`.

##### `inlayHints.variableTypes.suppressWhenTypeMatchesName`

Hides a type hint when the type and the variable or class property have the same name. Capitalization can differ.

- **Default**: `false` with the extension defaults.
- **Possible values**: `true` hides matching hints. `false` shows them.

**Note** The flat key is [`includeInlayVariableTypeHintsWhenTypeMatchesName`](#includeinlayvariabletypehintswhentypematchesname). The hints for variables or class properties must also be on.

If `getClient()` returns a `Client`, look next to `client` in `const client = getClient()` for `: Client`.

##### `preferences.autoImportEntrypointDirectorySearch`

Lets TypeScript also search package folders for more files it can suggest in imports.

- **Default**: Unset in TypeScript. Extra folder searching is off by default.
- **Possible values**: `true` searches package folders more broadly. `false` keeps the normal search, which still finds known deep imports.

**Note** The flat key is [`autoImportEntrypointDirectorySearch`](#autoimportentrypointdirectorysearch).

Type a symbol from an installed package and check the auto-import results for suggestions from deeper paths.

##### `preferences.autoImportFileExcludePatterns`

Keeps matching files out of automatic import suggestions.

- **Default**: Unset in TypeScript. No extra files are excluded.
- **Possible values**: An array of glob strings. Use `[]` for an empty list.

**Note** The flat key is [`autoImportFileExcludePatterns`](#autoimportfileexcludepatterns).

Type the name of an export from a file that matches the pattern and check the autocomplete list.

##### `preferences.autoImportSpecifierExcludeRegexes`

Keeps matching import paths out of automatic import suggestions.

- **Default**: Unset in TypeScript. No extra paths are excluded.
- **Possible values**: An array of regular expression strings. Use `[]` for an empty list.

**Note** The flat key is [`autoImportSpecifierExcludeRegexes`](#autoimportspecifierexcluderegexes).

Type an exported name and check whether Zed offers an import from a path that matches one of the expressions.

##### `preferences.importModuleSpecifier`

Controls the kind of path TypeScript chooses for an automatic import.

- **Default**: `"shortest"` in TypeScript.
- **Possible values**: `"shortest"` picks the shorter usable path. `"relative"` prefers a path starting with `./` or `../`. `"non-relative"` prefers an alias or package path. `"project-relative"` prefers relative imports within the same project and non-relative imports across project boundaries.

**Note** The flat key is [`importModuleSpecifierPreference`](#importmodulespecifierpreference).

Accept an auto-import for a file that can be reached by a relative path and a path alias.

##### `preferences.importModuleSpecifierEnding`

Controls how TypeScript writes the end of a path in an automatic import.

- **Default**: `"auto"` in TypeScript.
- **Possible values**: `"auto"` chooses from the file and project style. `"minimal"` shortens the path. `"index"` keeps `/index` when it names an index file. `"js"` uses a JavaScript file extension when applicable.

**Note** The flat key is [`importModuleSpecifierEnding`](#importmodulespecifierending). TypeScript follows module resolution rules when a path needs a file extension.

Accept an auto-import from a local `index.ts` file and compare the end of the import path.

##### `preferences.jsxAttributeCompletionStyle`

Controls what TypeScript puts after a completed JSX attribute name.

- **Default**: Unset in TypeScript. Use `"auto"` to have it choose quotes or braces.
- **Possible values**: `"auto"` chooses based on the attribute type. `"braces"` uses `={}`. `"none"` inserts only the attribute name.

**Note** The flat key is [`jsxAttributeCompletionStyle`](#jsxattributecompletionstyle).

Accept an attribute suggestion in a TSX or JSX tag and check what appears after its name.

##### `preferences.organizeImports.accentCollation`

Controls whether import sorting treats accented and unaccented letters as different.

- **Default**: `true` in TypeScript when using Unicode collation.
- **Possible values**: `true` distinguishes accents. `false` treats accented and unaccented forms alike.

**Note** The flat key is [`organizeImportsAccentCollation`](#organizeimportsaccentcollation). Applies to Unicode sorting, selected through `preferences.organizeImports.unicodeCollation` or a natural sort preset.

Run Organize Imports on names that differ only by an accent.

##### `preferences.organizeImports.caseFirst`

Controls whether uppercase or lowercase names come first when sorting imports.

- **Default**: `"default"` in TypeScript. There is no extra case priority.
- **Possible values**: `"default"` keeps the normal order. `"lower"` puts lowercase first. `"upper"` puts uppercase first.

**Note** The flat key is [`organizeImportsCaseFirst`](#organizeimportscasefirst). Applies to Unicode sorting when case matters.

Run Organize Imports on names such as `alpha` and `Alpha`.

##### `preferences.organizeImports.caseSensitivity`

Controls whether letter case matters when TypeScript sorts imports.

- **Default**: Unset in TypeScript. It tries to detect the style from existing imports.
- **Possible values**: `true` or `"caseInsensitive"` ignores case. `false` or `"caseSensitive"` distinguishes uppercase from lowercase. `"auto"` follows the existing import style.

**Note** The flat key is [`organizeImportsIgnoreCase`](#organizeimportsignorecase). An explicit `preferences.organizeImports.sort` preset takes priority.

Run Organize Imports on a mix of uppercase and lowercase names.

##### `preferences.organizeImports.locale`

Accepts the older locale setting for sorting imports.

- **Default**: Unset in the server settings. The older setting uses `"en"` as its default.
- **Possible values**: A locale string such as `"en"` or `"sv"`.

**Note** The flat key is [`organizeImportsLocale`](#organizeimportslocale).

Organize Imports produces the same order in Zed for either locale. TypeScript uses the same sorting rules across locales.

##### `preferences.organizeImports.numericCollation`

Controls whether TypeScript sorts digits in import names as numbers.

- **Default**: `false` in TypeScript.
- **Possible values**: `true` compares number values. `false` compares digits as text.

**Note** The flat key is [`organizeImportsNumericCollation`](#organizeimportsnumericcollation). Applies to Unicode sorting, selected through `preferences.organizeImports.unicodeCollation` or a natural sort preset.

Run Organize Imports on names such as `item2` and `item10`. With `true`, `item2` comes first.

##### `preferences.organizeImports.sort`

Chooses a preset for the order of imports.

- **Default**: `"auto"` in TypeScript.
- **Possible values**: `"auto"` tries to follow the existing order. `"ordinal"` compares character values and keeps case. `"ordinalIgnoreCase"` ignores case. `"natural"` uses Unicode sorting and keeps case. `"naturalIgnoreCase"` uses Unicode sorting and ignores case.

**Note** The flat key is [`organizeImportsSort`](#organizeimportssort). An explicit preset takes priority over `preferences.organizeImports.unicodeCollation` and `preferences.organizeImports.caseSensitivity`.

Run Organize Imports on a file with a mix of uppercase, lowercase, and accented names.

##### `preferences.organizeImports.typeOrder`

Controls where named type-only imports go in a list of named imports.

- **Default**: `"auto"` in TypeScript. It tries to detect the existing order and uses `"last"` as a fallback.
- **Possible values**: `"auto"` detects the order. `"first"` puts types first. `"last"` puts them last. `"inline"` sorts types and values together by name.

**Note** The flat key is [`organizeImportsTypeOrder`](#organizeimportstypeorder).

Run Organize Imports on a statement such as `import { value, type Item } from "./items"`.

##### `preferences.organizeImports.unicodeCollation`

Chooses the kind of comparison TypeScript uses when sorting imports.

- **Default**: `"ordinal"` in TypeScript.
- **Possible values**: `"ordinal"` compares character values. `"unicode"` uses natural sorting with settings for accents, case, and numbers.

**Note** The flat key is [`organizeImportsCollation`](#organizeimportscollation). An explicit `preferences.organizeImports.sort` preset takes priority.

Run Organize Imports on names with accents or numbers and compare their order.

##### `preferences.preferTypeOnlyAutoImports`

Prefers `import type` when TypeScript adds an import for a name used only as a type.

- **Default**: Unset in TypeScript. The extra preference is off by default.
- **Possible values**: `true` prefers type-only imports. `false` uses the normal rules.

**Note** The flat key is [`preferTypeOnlyAutoImports`](#prefertypeonlyautoimports). Compiler options such as `verbatimModuleSyntax` can still require a type-only import.

Accept an auto-import while typing a type annotation and look for `import type` or a `type` marker in the import.

##### `preferences.quoteStyle`

Controls the kind of quotes TypeScript uses when it writes an import or other string in an edit.

- **Default**: Unset in TypeScript. It uses the file’s style when it can detect it.
- **Possible values**: `"auto"` follows the file’s style. `"double"` uses double quotes. `"single"` uses single quotes.

**Note** The flat key is [`quotePreference`](#quotepreference).

Accept a completion that adds an import and check the quotes around its path.

##### `preferences.useAliasesForRenames`

Lets TypeScript add aliases during a rename to preserve a public or property name.

- **Default**: Unset in TypeScript. Rename aliases are allowed by default.
- **Possible values**: `true` permits aliases in rename edits. `false` turns off that behavior.

**Note** The flat key is [`providePrefixAndSuffixTextForRename`](#provideprefixandsuffixtextforrename).

Rename a local value used as an object shorthand property and check whether TypeScript keeps the original property name.

##### `referencesCodeLens.enabled`

Shows how many places refer to declarations such as classes, interfaces, and exported functions.

- **Default**: `true` from the extension.
- **Possible values**: `true` shows reference counts. `false` hides them.

**Note** The flat key is [`referencesCodeLensEnabled`](#referencescodelensenabled).

Look above an exported function that is called elsewhere for its reference count.

##### `referencesCodeLens.showOnAllFunctions`

Adds reference counts above function declarations that have no `export` keyword.

- **Default**: `true` from the extension.
- **Possible values**: `true` includes local functions. `false` limits counts on function declarations to exported functions.

**Note** The flat key is [`referencesCodeLensShowOnAllFunctions`](#referencescodelensshowonallfunctions). `referencesCodeLens.enabled` must also be `true`.

Look above a local helper function that is called elsewhere in the same file.

##### `suggest.autoImports`

Offers exported symbols from other modules when you type an unqualified name.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` includes auto-import suggestions. `false` leaves them out.

**Note** The flat key is [`includeCompletionsForModuleExports`](#includecompletionsformoduleexports).

Type the name of an export from another file and look for a completion that adds an import.

##### `suggest.classMemberSnippets.enabled`

Offers completions that fill in a whole class member, including its declaration.

- **Default**: Unset in TypeScript. These snippets are off by default.
- **Possible values**: `true` offers whole-member snippets. `false` leaves them out.

**Note** The flat key is [`includeCompletionsWithClassMemberSnippets`](#includecompletionswithclassmembersnippets).

Start implementing an interface in a class and check whether accepting a method suggestion inserts the declaration.

##### `suggest.includeAutomaticOptionalChainCompletions`

Offers property completions that change `.` to `?.` when the value may be `null` or `undefined`.

- **Default**: Unset in TypeScript. These completions are on by default.
- **Possible values**: `true` offers these completions. `false` turns off the `?.` completions.

**Note** The flat key is [`includeAutomaticOptionalChainCompletions`](#includeautomaticoptionalchaincompletions).

Type `.` after a nullable value and pick a suggested member to see whether TypeScript inserts `?.`.

##### `suggest.includeCompletionsForImportStatements`

Offers complete import statements while you type an import.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` offers these suggestions. `false` turns them off.

**Note** The flat key is [`includeCompletionsForImportStatements`](#includecompletionsforimportstatements).

Start typing an import such as `import write` and look for a suggestion that adds both the name and its source.

##### `suggest.jsdoc.enabled`

Offers a JSDoc comment template for a function.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` offers templates. `false` turns off these suggestions.

**Note** The flat key is [`completeJSDocs`](#completejsdocs). TypeScript also accepts `suggest.completeJSDocs` when `suggest.jsdoc.enabled` is missing.

Type `/**` above a function and open autocomplete to look for the JSDoc template.

##### `suggest.jsdoc.generateReturns`

Controls whether a generated JSDoc template includes an `@returns` line for a function that returns a value.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` adds the line when the function returns a value. `false` leaves it out.

**Note** The flat key is [`generateReturnInDocTemplate`](#generatereturnindoctemplate).

Accept a JSDoc template above a function that returns a value and check for `@returns`.

##### `suggest.objectLiteralMethodSnippets.enabled`

Offers a method declaration when you complete a method name inside an object.

- **Default**: Unset in TypeScript. These snippets are off by default.
- **Possible values**: `true` offers the declaration as a completion. `false` leaves it out.

**Note** The flat key is [`includeCompletionsWithObjectLiteralMethodSnippets`](#includecompletionswithobjectliteralmethodsnippets).

Create an object with a type that expects a method. Start typing the method name and check the suggested insert text.

##### `tsserver.automaticTypeAcquisition.enabled`

Controls whether TypeScript can fetch type definitions for JavaScript projects.

- **Default**: Unset in TypeScript. The server can fetch types when the project calls for them.
- **Possible values**: `true` allows automatic downloads. `false` turns them off.

**Note** The flat key is [`automaticTypeAcquisitionEnabled`](#automatictypeacquisitionenabled). A value here takes priority over `disableAutomaticTypeAcquisition`.

In a JavaScript project with an untyped package, watch for package types to appear in hover text or autocomplete.

##### `validate.enabled`

Controls whether the language server checks files and reports diagnostics.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` enables diagnostics. `false` turns them off.

**Note** The flat key is [`validateEnabled`](#validateenabled). TypeScript also accepts `validate.enable` when `validate.enabled` is missing.

Introduce a type error and look for it in the editor or project diagnostics view.

##### `workspaceSymbols.excludeLibrarySymbols`

Filters library declaration symbols out of the project symbol search.

- **Default**: `true` in TypeScript.
- **Possible values**: `true` filters out library symbols. `false` includes eligible library symbols.

**Note** The flat key is [`excludeLibrarySymbolsInNavTo`](#excludelibrarysymbolsinnavto).

Run Go to Symbol in Project in Zed and search for a symbol from a library declaration.

##### `workspaceSymbols.scope`

Controls whether TypeScript searches all open projects or just the projects that contain the current file.

- **Default**: `"allOpenProjects"` in TypeScript.
- **Possible values**: `"allOpenProjects"` searches all open projects. `"currentProject"` narrows the search when the editor sends the current file with the request.

**Note** The flat key is [`workspaceSymbolsScope`](#workspacesymbolsscope). Requires TypeScript 7.1 or later.

Zed’s Go to Symbol in Project sends a query without the current file. In Zed, both values search the open projects.

### Example Zed settings

This example sets the startup log level to warnings and errors, shows parameter names for literal arguments, and uses single quotes for auto-imports.

```json
{
  "inlay_hints": { "enabled": true },
  "lsp": {
    "tsgo-ls": {
      "initialization_options": { "logVerbosity": 4 },
      "settings": {
        "editor": { "includeInlayParameterNameHints": "literals" },
        "js/ts": {
          "preferences": { "quoteStyle": "single" }
        }
      }
    }
  }
}
```

## Development checks

```sh
rustup target add wasm32-wasip2
cargo fmt --all
cargo test --locked
cargo clippy --locked --target wasm32-wasip2
cargo build --locked --release --target wasm32-wasip2
```

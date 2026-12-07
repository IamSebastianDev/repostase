# Product principles

Bytewinter is free, open source, flexible, extendible and beautiful. Weigh every decision on a feature against the five principles in `README.md`, and say so when an idea or a request works against one.

# Testing principles

- Tests encode product requirements. Test observable behavior, not implementation details.
- No unit tests. Prefer integration tests that exercise real collaborators together.
- No mocking, including spies, stubs and handwritten fakes. If a test requires a substitute for real behavior, leave it out. Plain input fixtures are fine.
- Test deterministic code only. A test that can randomly fail undermines the suite. Wait for work to complete rather than relying on fixed sleeps or timing guesses.
- Every test needs a reason to exist: a product requirement or a concrete failure mode worth checking again. Don't add tests just to increase the test count.
- Enforce behavior we want to keep as the product develops. Tests should survive feature changes that preserve requirements; don't freeze implementation choices or limitations of unfinished features.

# Coding principles

These apply to all code in this repository, including tests and configuration.

Don't format by hand or run a formatter yourself: the git hooks format what is committed.

## Organization

- Group by domain first. Keep the code for a domain together. Within that domain, group by concern where it helps navigation.
- One exported concern per file. A function and its related types belong together. Give unrelated exports their own files.
- Keep tests out of `src`. They live in `./tests` at the package or crate root, mirroring the domain folders, with shared helpers in `tests/fixtures`. TypeScript and Rust use the same layout.
- Shared configuration lives in `packages/@repository/configs`. Every workspace extends it from the package root, with no nested tsconfig files: `tsconfig.json` type checks `src` and `tests`, `tsconfig.build.json` emits `src`.

## Control flow

- Treat `if/else` as a smell. Nested branches often mean a function owns too many decisions. When the domain has distinct states or variants, model them in the data and branch on those. Use guard clauses to keep the main path flat. Keep an `else` when it makes the logic clearer.
- Keep functions focused. A function with eight unrelated outcomes probably owns too much control flow. Split it into named steps. Keep helpers local when they belong to one flow, and move them to module scope when they stand on their own.
- Keep it lean. Handle edge cases as they arise. Validate input at the boundary, then trust the validated data downstream.
- The less code, the better. Fix what breaks; don't necessarily defend against everything, or optimise, up front.
- Default to immutability. Prefer `const` and avoid mutating existing values where practical. Use `let` when reassignment makes the logic clearer.

## Composition

- Compose small pieces. Build functions and objects that can be combined to extend behavior. Prefer composition over inheritance.
- Use higher-order functions. Bind configuration, state, or behavior once and return the handler, predicate, or cleanup function the caller needs.
- Prefer named arrow exports for ordinary functions: `export const name = (...) => ...`.

## TypeScript

- Prefer `type` aliases over interfaces.
- Let TypeScript infer. Type inputs and contracts that need to be declared. Let local variables and return types infer, including on exported functions.
- Keep parameters on one line. If the formatter wraps the parameter list, switch to an explicitly typed options object and destructure it in the signature.
- Lean on destructuring and property shorthand. Pull out the values you need and use shorthand when constructing objects.

## Rust

Rust has to stay reviewable for someone who doesn't write it daily.

- Chains and builders are welcome as long as each fits on one line. When one doesn't, split it into named intermediate values, move a closure into a named function, or use a `for` loop, whichever reads best.
- Name the steps. A well-named variable or helper explains more than a clever expression.
- Prefer early returns (`let ... else`, `?`) over nested `match` and `if let`.
- Explain Rust-specific constructs in plain words where their purpose isn't obvious, such as lifetimes, trait bounds or `transpose`.

## Readability and documentation

- Model code as a flow of data through processors to an end result. Prefer declarative over imperative wherever possible.
- Give code rhythm. Code should read like poetry. Use names, whitespace, and logical blocks to make the sequence feel natural.
- Document the thought process. Write freely about intent, assumptions, and tradeoffs. Let the code explain individual lines.
- Doc comments (`///`, `/** */`) are autocomplete hints: say briefly what something is or does, and keep reasoning out of them.
- Reasoning lives next to the code it explains. Divide a function into logical blocks and open a block with a comment on why the lines below do what they do. Above a type or constant, use a plain comment before the doc comment.

## Styling

- Prefer fluid layouts that adapt to the viewport by themselves, such as flex wrapping and intrinsic sizing, over breakpoints. A measured breakpoint goes stale as soon as the content changes.
- Use Tailwind utilities inline. Where that gets unreadable, move to a CSS file beside the component and use `@apply`.
- Colours and fonts are theme tokens in `@bytewinter/ui/theme.css`; don't hard-code them in components. The whole look is themeable by overriding tokens.
- Avoid arbitrary values such as `text-[13px]`. Use the scale, or add the value to the theme when there is a good reason to deviate.

## Nørd

- Keep state as close to its consumer as possible, and only as high up as necessary; this differs from other frameworks. Singleton state lives at module level, component state in the component, and instance state comes from a factory.
- Don't add `$withKey` when items already have stable identities; returning the item itself only repeats what `$each` does.
- Pick between components with a dictionary lookup rather than a `switch`.
- Skip ARIA attributes.
- Directives are the home for DOM behaviour such as turning and patching.
- Enhance what HTML already does instead of rebuilding it: start from the native element, such as `dialog`, `details`, `input` or `button`, and add what is missing with a directive.
- Express state and change with attributes and CSS rather than JavaScript control flow: set a `data-*` attribute and let a selector respond. Don't use native attributes for our own logic. Reach for `$if` or `$each` only when the elements themselves have to differ.
- If you are not sure about a pattern, ask the User on how to best handle it.

# frozen_string_literal: true

# Writes every theme key Asciidoctor PDF reads, one on a line: those its code
# names, those of the themes it ships, and those it reads while converting
# documents that have every construct it renders, under every theme it ships.
#
# Run by `keys.sh`, inside the container.

require 'asciidoctor/pdf'
require 'tmpdir'

ThemeData = Asciidoctor::PDF::ThemeData
Loader = Asciidoctor::PDF::ThemeLoader
READ = Set.new

# Remembers every key read, by either of the two ways the converter reads one.
module Remembering
  def [](name)
    READ << name.to_s
    super
  end

  def method_missing(name, *args)
    READ << name.to_s unless name.to_s.end_with? '='
    super
  end

  def respond_to_missing?(name, include_all = false)
    READ << name.to_s
    super
  end
end
ThemeData.prepend Remembering

# What the code names as a key outright.
NOT_KEYS = %w(each_pair delete_field to_h respond_to table dup eql font_catalog font_fallbacks resolve_color style_for).freeze
lib = File.dirname Gem.loaded_specs['asciidoctor-pdf'].full_gem_path + '/lib/x'
named = Dir["#{lib}/**/*.rb"].flat_map do |file|
  File.read(file).scan(/\btheme\.([a-z][a-z0-9_]*[a-z0-9])\b(?!\s*=[^=])/).flatten
end
named = named.select { |key| key.include? '_' } - NOT_KEYS

# Every construct, and every place a theme reaches.
SVG = '<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10"><rect width="20" height="10"/></svg>'
CORPUS = <<~'ADOC'
  = Document Title: With a Subtitle
  Author Name <author@example.org>; Second Author <https://example.org[Site]>
  v1.0, 2026-01-01: Remark
  :doctype: book
  :toc:
  :sectnums:
  :experimental:
  :source-highlighter: rouge
  :title-logo-image: image:logo.svg[]
  :front-cover-image: image:logo.svg[]
  :back-cover-image: image:logo.svg[]
  :page-background-image: image:logo.svg[]
  :title-page-background-image: image:logo.svg[]
  :page-foreground-image: image:logo.svg[]
  :pdf-page-size: A4
  :chapter-signifier: Chapter
  :part-signifier: Part
  :appendix-caption: Appendix
  :footnote-title: Notes

  [abstract]
  .Abstract
  An abstract, with a first line.

  [preface]
  == Preface

  A preface.

  = Part One

  [partintro]
  An introduction to the part.

  == Chapter

  Text with *strong*, _emphasis_, `code`, #mark#, ^super^, ~sub~, [.underline]#under#,
  [.line-through]#through#, [.big]#big#, [.small]#small#, [.red]#red#, kbd:[Ctrl+C],
  btn:[OK], menu:File[Save], https://example.org[a link], <<anchor,a reference>>,
  a footnote.footnote:[The note.] and an index term.(((Index, Term))) And indexterm:[Other].
  image:logo.svg[inline,10] icon:heart[] and a +passthrough+ and a hard +
  break.

  [[anchor]]
  === Section Two

  ==== Three

  ===== Four

  ====== Five

  [discrete]
  == A Discrete Heading

  .A Listing
  [source,ruby,linenums]
  ----
  puts 'hello' # <1>
  ----
  <1> A callout.

  ....
  A literal block.
  ....

  .An Example
  ====
  An example.
  ====

  .A Sidebar
  ****
  A sidebar.
  ****

  [quote,Author,Source]
  ____
  A quote.
  ____

  [verse,Poet,Poem]
  ____
  A verse.
  ____

  [NOTE]
  A note.

  [TIP]
  A tip.

  [IMPORTANT]
  Important.

  [WARNING]
  A warning.

  [CAUTION]
  A caution.

  .A Table
  [%header%footer,cols="1,2a,1m,1e,1s,1l,1h",frame=all,grid=all,stripes=even]
  |===
  |H1 |H2 |H3 |H4 |H5 |H6 |H7
  |a |* item |m |e |s |l |h
  2+|span |x |y |z |w |v
  |f1 |f2 |f3 |f4 |f5 |f6 |f7
  |===

  [horizontal]
  Term:: Description
  Other:: Description

  Term:: Description

  [qanda]
  What?:: That.

  * [x] checked
  * [ ] unchecked
  * plain
  ** nested
  *** deeper

  . one
  .. two
  ... three

  [square]
  * square

  [circle]
  * circle

  [disc]
  * disc

  [none]
  * none

  [no-bullet]
  * no bullet

  [lowerroman]
  . roman

  ---

  <<<

  .An Image
  image::logo.svg[Logo,100,align=center]

  video::abc[youtube]

  audio::sound.mp3[]

  [stem]
  ++++
  x
  ++++

  [glossary]
  == Glossary

  [glossary]
  Term:: Meaning

  [bibliography]
  == Bibliography

  * [[[ref1]]] A reference.

  [appendix]
  == An Appendix

  An appendix.

  [index]
  == Index
ADOC

Dir.mktmpdir do |dir|
  File.write File.join(dir, 'logo.svg'), SVG
  File.write File.join(dir, 'book.adoc'), CORPUS
  File.write File.join(dir, 'article.adoc'), CORPUS.sub(':doctype: book', ':doctype: article')
    .sub("= Part One\n\n[partintro]\nAn introduction to the part.\n\n", '')
  themes = Loader::BundledThemeNames.sort
  documents = %w(book.adoc article.adoc)
  media = %w(screen print prepress)
  # Labels are words without icons, and symbols with them.
  icons = ['font', nil]
  themes.product(documents, media, icons).each do |theme, document, medium, icon|
    Asciidoctor.convert_file File.join(dir, document),
      backend: 'pdf', safe: :safe, base_dir: dir, to_file: File.join(dir, 'out.pdf'),
      attributes: { 'pdf-theme' => theme, 'media' => medium, 'icons' => icon }
  end
end

shipped = Loader::BundledThemeNames.flat_map { |name| (Loader.load_theme name).to_h.keys.map(&:to_s) }
keys = (READ.to_a + named + shipped).reject { |key| key.start_with?('__') || !(key.match? /\A[a-z0-9_-]+\z/) }
keys -= NOT_KEYS
File.write ARGV.fetch(0), "#{keys.uniq.sort.join "\n"}\n"

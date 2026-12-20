# frozen_string_literal: true

# Writes what Asciidoctor PDF's own loader makes of each theme it ships, one
# key on a line, for `adocpdf-theme` to compare its own loader with.
#
# Run by `themes.sh`, inside the container.

require 'asciidoctor/pdf'

Loader = Asciidoctor::PDF::ThemeLoader

def written(value)
  case value
  when nil then '~'
  when Float then value == value.to_i ? value.to_i.to_s : format('%.6f', value)
  when Array then "[#{value.map { |item| written item }.join ', '}]"
  when String then %("#{value.gsub(/[^ -~]/) { |letter| format '<U+%04X>', letter.ord }}")
  else value.to_s
  end
end

out = ARGV.fetch 0
Loader::BundledThemeNames.sort.each do |name|
  theme = Loader.load_theme name
  lines = theme.to_h.filter_map do |key, value|
    next if key.to_s.start_with?('__') || key == :font_catalog

    "#{key} = #{written value}"
  end
  (theme.font_catalog || {}).each do |family, faces|
    faces.each { |style, path| lines << "font_catalog #{family} #{style} = #{File.basename path}" }
  end
  File.write File.join(out, "#{name}.txt"), "#{lines.sort.join "\n"}\n"
end

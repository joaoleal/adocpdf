# frozen_string_literal: true

# Writes how Prawn measures the TrueType font at ARGV[0], each number read
# through Prawn's own code:
#
#   units_per_em U
#   ascender A / descender D / line_gap G   in thousandths, as Prawn truncates
#   width CODE W                            for every code point the font maps
#   kern LEFT RIGHT:K RIGHT:K ...           the pairs Prawn kerns, by code
#                                           point, in the font's own units
#
# Prawn kerns a pair by K * 1000.0 / U thousandths, unrounded, and reads only
# the first subtable of the legacy `kern` table. A glyph that several code
# points map to is written under the lowest.

require 'prawn'

font = Prawn::Fonts::TTF.new Prawn::Document.new, ARGV.fetch(0), {}
ttf = font.instance_variable_get :@ttf
codes = ttf.cmap.unicode.first.code_map
first = {}
codes.keys.sort.each { |code| first[codes[code]] ||= code }

puts "units_per_em #{ttf.header.units_per_em}"
# The unscaled numbers: the public readers multiply them by the size.
%w[ascender descender line_gap].each do |name|
  puts "#{name} #{font.instance_variable_get :"@#{name}"}"
end
codes.keys.sort.each do |code|
  # Prawn gives the line feed no width, whatever the font says; it is never
  # drawn.
  next if codes[code].zero? || code == 10

  puts "width #{code} #{font.send :character_width_by_code, code}"
end
by_left = Hash.new { |hash, key| hash[key] = [] }
font.send(:kern_pairs_table).each do |(left, right), amount|
  next unless first[left] && first[right]

  by_left[first[left]] << [first[right], amount]
end
by_left.keys.sort.each do |left|
  pairs = by_left[left].sort.map { |right, amount| "#{right}:#{amount}" }
  puts "kern #{left} #{pairs.join ' '}"
end

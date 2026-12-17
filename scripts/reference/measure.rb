# frozen_string_literal: true

# Writes down where everything in a PDF is: each piece of text with its page,
# place, size, font and colour, and each line and box with its geometry.
#
# Places are in points from the top left corner of the page. A piece of text is
# placed by the start of its baseline.
#
# Run by `measure.sh`, inside the container: measure.rb FILE.pdf > FILE.txt

require 'pdf-reader'

class Measurer
  attr_accessor :state, :lines

  def initialize
    @lines = []
    @fill = @stroke = '000000'
    @colors = []
    @path = []
    @width = 1.0
    @dash = false
  end

  def page=(page)
    @number = page.number
    @height = page.attributes[:MediaBox][3].to_f
    @state = PDF::Reader::PageState.new page
    @path = []
    @font = nil
  end

  def save_graphics_state
    @state.save_graphics_state
    @colors.push [@fill, @stroke, @width, @dash]
  end

  def restore_graphics_state
    @state.restore_graphics_state
    @fill, @stroke, @width, @dash = @colors.pop
  end

  def concatenate_matrix(*matrix) = @state.concatenate_matrix(*matrix)
  def begin_text_object = @state.begin_text_object
  def end_text_object = @state.end_text_object
  def set_text_font_and_size(*args) = @state.set_text_font_and_size(*args)
  def set_character_spacing(*args) = @state.set_character_spacing(*args)
  def set_word_spacing(*args) = @state.set_word_spacing(*args)
  def set_horizontal_text_scaling(*args) = @state.set_horizontal_text_scaling(*args)
  def set_text_leading(*args) = @state.set_text_leading(*args)
  def set_text_rise(*args) = @state.set_text_rise(*args)
  def move_text_position(*args) = @state.move_text_position(*args)
  def set_text_matrix_and_text_line_matrix(*args) = @state.set_text_matrix_and_text_line_matrix(*args)
  def move_to_start_of_next_line = @state.move_to_start_of_next_line

  # What is drawn on every page alike is often drawn once, and referred to.
  def invoke_xobject(label)
    @state.invoke_xobject(label) do |object|
      object.walk self if object.is_a? PDF::Reader::FormXObject
    end
  end

  def show_text(string) = show_text_with_positioning([string])

  def show_text_with_positioning(parts)
    font = @state.current_font
    x, y = @state.trm_transform 0, 0
    size = vertical_scale
    text = +''
    parts.each do |part|
      if part.is_a? String
        font.unpack(part).each do |glyph|
          text << font.to_utf8([glyph].pack(font.encoding.unpack)).to_s rescue text << '?'
          @state.process_glyph_displacement font.glyph_width(glyph) / 1000.0, 0, glyph == 32
        end
      else
        @state.process_glyph_displacement 0, part, false
      end
    end
    ending, = @state.trm_transform 0, 0
    name = font.basefont.to_s.sub(/\A\h{6}\+|\A[A-Z]{6}\+/, '')
    place = [x, @height - y, ending - x].map { |value| number value }
    @lines << "text #{@number} #{place.join ' '} #{number size} #{name} #{@fill} #{text.unicode_normalize(:nfc).inspect}"
  end

  def set_rgb_color_for_nonstroking(*rgb) = @fill = hex(rgb)
  def set_rgb_color_for_stroking(*rgb) = @stroke = hex(rgb)
  def set_gray_for_nonstroking(gray) = @fill = hex([gray] * 3)
  def set_gray_for_stroking(gray) = @stroke = hex([gray] * 3)
  def set_color_for_nonstroking_and_special(*color) = @fill = hex(color)
  def set_color_for_stroking_and_special(*color) = @stroke = hex(color)
  def set_color_for_nonstroking(*color) = @fill = hex(color)
  def set_color_for_stroking(*color) = @stroke = hex(color)
  def set_line_width(width) = @width = width * @state.ctm_transform(1, 0).then { |x, _| x - @state.ctm_transform(0, 0)[0] }.abs
  def set_line_dash(dash, _phase) = @dash = !dash.empty?

  def append_rectangle(x, y, width, height)
    @path << at(x, y) << at(x + width, y + height)
  end

  def begin_new_subpath(x, y) = @path << at(x, y)
  def append_line(x, y) = @path << at(x, y)
  def append_curved_segment(*points) = @path << at(*points.last(2))
  def append_curved_segment_final_point_replicated(*points) = @path << at(*points.last(2))
  def append_curved_segment_initial_point_replicated(*points) = @path << at(*points.last(2))

  def stroke_path = shape(stroke: true)
  def close_and_stroke_path = shape(stroke: true)
  def fill_path_with_nonzero = shape(fill: true)
  def fill_path_with_even_odd = shape(fill: true)
  def fill_stroke = shape(fill: true, stroke: true)
  def close_fill_stroke = shape(fill: true, stroke: true)
  def end_path = @path = []

  private

  def at(x, y)
    x, y = @state.ctm_transform x, y
    [x, @height - y]
  end

  def vertical_scale
    origin = @state.trm_transform 0, 0
    above = @state.trm_transform 0, 1
    above[1] - origin[1]
  end

  def shape(fill: false, stroke: false)
    return if @path.empty?

    xs, ys = @path.transpose
    box = [xs.min, ys.min, xs.max - xs.min, ys.max - ys.min].map { |value| number value }
    looks = []
    looks << "fill #{@fill}" if fill
    looks << "stroke #{@stroke} #{number @width}#{' dashed' if @dash}" if stroke
    @lines << "shape #{@number} #{box.join ' '} #{looks.join ' '}"
    @path = []
  end

  def hex(color)
    case color.length
    when 1 then hex(color * 3)
    when 3 then color.map { |part| format '%02X', (part * 255).round }.join
    else color.map { |part| number part * 100 }.join ','
    end
  end

  def number(value)
    format '%.2f', value.round(2) + 0.0
  end
end

measurer = Measurer.new
PDF::Reader.new(ARGV.fetch(0)).pages.each { |page| page.walk measurer }
puts measurer.lines

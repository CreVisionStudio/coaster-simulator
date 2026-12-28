"""Specialize the shared benchmark exporter for a movable camera and dynamic parts."""
from pathlib import Path
import sys
source = Path('../benchmark/capture.gd').read_text()
source = source[:source.index('# Record control layout')]
source = source[:source.index('\t# Conservative')] + source[source.index('\tvar a := mesh.surface_get_arrays'):]
source = source.replace('extends RefCounted', 'extends RefCounted\nvar part := 0')
source = source.replace('\tcontrols(park.overlay_panel, FileAccess.open(path + ".tsv", FileAccess.WRITE))','')
source = source.replace('file.store_32(2)', 'file.store_32(2)\n\tfile.store_32(part)')
source = source.replace('var basis := xf', 'var directions := PackedVector3Array()\n\tdirections.resize(n)\n\tvar basis := xf')
source = source.replace('light = 0.42 + 0.58 * maxf(0, normal.dot(sun))', 'directions[j] = normal')
source = source.replace('file.store_buffer(pos.to_byte_array())','file.store_buffer(pos.to_byte_array())\n\tfile.store_buffer(directions.to_byte_array())')
source = source.replace('img.clear_mipmaps()', '''img.clear_mipmaps()
	if maxi(img.get_width(),img.get_height()) > 512:
		var ratio := 512.0 / maxi(img.get_width(),img.get_height())
		img.resize(maxi(1,int(img.get_width()*ratio)),maxi(1,int(img.get_height()*ratio)),Image.INTERPOLATE_LANCZOS)''')
Path(sys.argv[1], 'capture.gd').write_text(source)

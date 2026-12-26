# SDL implementation

Start with the [portable routines](src/README.md) for drawing, conversion,
stream formats and event calculations. Both the native SDL library and
RustV's standard library use these sources. The portable snapshot in
RustV contains this guide, the source directory and the license notices.

In the RustV-SDL repository, `port/adapter/` implements the native calling
convention, resource ownership and platform drivers. `port/cmake/` selects
the sources for each target. See the [direct build guide](https://github.com/ktheindifferent/RustV-SDL/blob/main/docs/direct.md)
for build profiles and client examples.

Keep [the SDL notice](LICENSE.txt), [rotation notice](LICENSE.rotate.txt)
and [YUV conversion notice](LICENSE.yuv2rgb.txt) with the sources.

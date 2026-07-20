if(NOT EXISTS "/home/kriscg/Graficas_computadoras_ejercicios/raylib_laboratorio1/target/debug/build/raylib-sys-7964e70a2003e60a/out/build/install_manifest.txt")
  message(FATAL_ERROR "Cannot find install manifest: /home/kriscg/Graficas_computadoras_ejercicios/raylib_laboratorio1/target/debug/build/raylib-sys-7964e70a2003e60a/out/build/install_manifest.txt")
endif()

file(READ "/home/kriscg/Graficas_computadoras_ejercicios/raylib_laboratorio1/target/debug/build/raylib-sys-7964e70a2003e60a/out/build/install_manifest.txt" files)
string(REGEX REPLACE "\n" ";" files "${files}")
foreach(file ${files})
  message(STATUS "Uninstalling $ENV{DESTDIR}${file}")
  if(IS_SYMLINK "$ENV{DESTDIR}${file}" OR EXISTS "$ENV{DESTDIR}${file}")
    exec_program(
      "/usr/bin/cmake" ARGS "-E remove \"$ENV{DESTDIR}${file}\""
      OUTPUT_VARIABLE rm_out
      RETURN_VALUE rm_retval
      )
    if(NOT "${rm_retval}" STREQUAL 0)
      message(FATAL_ERROR "Problem when removing $ENV{DESTDIR}${file}")
    endif()
  else(IS_SYMLINK "$ENV{DESTDIR}${file}" OR EXISTS "$ENV{DESTDIR}${file}")
    message(STATUS "File $ENV{DESTDIR}${file} does not exist.")
  endif()
endforeach()

### Home and Explore.

# $part is the time of day: morning, afternoon or evening.
home-greeting = { $part ->
    [morning] Buenos días
    [afternoon] Buenas tardes
   *[evening] Buenas noches
}
# $name is the listener's first name.
home-greeting-named = { $part ->
    [morning] Buenos días, { $name }
    [afternoon] Buenas tardes, { $name }
   *[evening] Buenas noches, { $name }
}
home-recently-played = Escuchado recientemente
home-empty-title = Aún no hay nada por aquí
home-empty-body = YouTube Music no envió nada para el inicio esta vez. Explora las novedades o vuelve a intentarlo.
home-empty-body-signed-out = Inicia sesión para tener un inicio hecho con lo que te gusta, o explora las novedades y lo más popular.
explore-new = Novedades
explore-charts-for = Éxitos de
explore-charts-global = Global

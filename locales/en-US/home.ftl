### Home and Explore.

# $part is the time of day: morning, afternoon or evening.
home-greeting = { $part ->
    [morning] Good morning
    [afternoon] Good afternoon
   *[evening] Good evening
}
# $name is the listener's first name.
home-greeting-named = { $part ->
    [morning] Good morning, { $name }
    [afternoon] Good afternoon, { $name }
   *[evening] Good evening, { $name }
}
home-recently-played = Recently played
home-empty-title = Nothing here yet
home-empty-body = YouTube Music didn't send anything for Home this time. Explore what's new, or try again.
home-empty-body-signed-out = Sign in for a Home made from what you like, or explore what's new and popular.
explore-new = New releases
explore-charts-for = Charts for
explore-charts-global = Global

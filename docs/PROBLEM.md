# Problem Definition

## 1. The problem
Households can't see when their food is being stored in conditions that make it
spoil early — a warm, humid pantry or a fridge left open — so food is thrown away
before anyone notices anything was wrong.

## 2. Who has it
Families in hot climates (starting with my own household in Israel), where heat and
humidity shorten the life of fresh food.

## 3. Evidence
- In 2022 the world wasted 1.05 billion tonnes of food — almost one-fifth of all
  food available to consumers. (UNEP, Food Waste Index Report 2024)
- 60% of that waste happened in households; the average person wastes 79 kg of
  food a year at home. (UNEP, Food Waste Index Report 2024)
- Hotter countries show more household food waste per capita, partly due to weak
  cold chains. (UNEP, Food Waste Index Report 2024)
- Meanwhile ~645 million people faced hunger in 2025. (FAO et al., SOFI 2026)

## 4. Why this problem
Unlike other problems, like limited food supply, waste is a manageable problem. Waste appears commonly across most households on earth, food waste hurts the global economy and fuels climate change, nature loss and pollution (UNEP, 2024). And with that, it is really controllable with technology. Handling food waste can go to a bunch of ways: Rotten/spoiled food in the kitchen, uneaten meals, overbuying groceries, unplanned shopping, ignoring leftovers, misreading date labels and tossing edible parts. We chose to handle rotten/spoiled food in the kitchen, since this is common across many homes and families, and can be reduced with sensors, home applications and gadgets. And when we compare waste to a problem like affordability-driven hunger: Which can't be solved with an application, due to prices and conflicts, and we can't make an application or product that can contribute to the solution to this. While waste can be handled in home kitchens with sensors and home gadgets.

## 5. What the app does
A device in each storage zone (pantry, fridge) streams temperature and humidity.
The app turns that history into:
- current status per zone (OK / at risk)
- an alert when conditions go wrong (door open, too warm, too humid)
- estimated freshness left for each food item, computed from how it was
    actually stored (time-temperature history), not just the printed date
 
## 6. The 3-minute judge story (offline, no hardware)
- 0:00–0:30 — Entry screen: "60% of food waste happens at home: This application watches how your food is stored and warns you before it spoils."
- 0:30–1:30 — Replay of a real week recorded in my kitchen: each zone's status, and each food's freshness.
- 1:30–2:30 — A hot afternoon: the pantry reaches 31 °C. The tomatoes' freshness drops from 5 days to 2. Alert: "Move the tomatoes to the fridge."
- 2:30–3:00 — Under the hood: the telemetry my own RP2350 firmware recorded: frames received, CRC errors, sample rate.

## 7. Scope
- In: pantry zone (DHT11) now; fridge zone (SHT31 + door switch) after the order arrives
- Out (stretch): home-screen widget

## 8. Related work
- Expiry-date apps (Shelf Lyfe, FreshFridge) track printed dates — they don't
  know how the food was actually stored.
- Waste-Not! (Newcastle University, 2026) — research system using gas sensing
  inside fridges.
- Time-temperature indicators — smart labels used in industrial supply chains.
  **My difference:** Expiry-date apps don't know how food was stored, and time-temperature tracking exists mostly in industrial supply chains. I bring that idea into the home: low-cost sensors in each storage zone (temperature/humidity sensors), and an app that estimates each food's remaining freshness from how it was actually stored, starting with hot-climate pantries where heat shortens shelf life.
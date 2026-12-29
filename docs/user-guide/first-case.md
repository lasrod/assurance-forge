# Your first case

Build a small safety case in about ten minutes: one claim, the argument for
it, a piece of evidence, and a gap you leave on purpose. It works the same
[in your browser](https://app.assurance-forge.com) and on the desktop.

In the application, **Help ▸ Your first case…** opens a short version
of these steps in English or Japanese. You can read it offline once
the application has loaded. Close the guide to work on the case.

The case is about a kettle that boils dry. It is made up, and so is its test
report.

## 1. State the claim

Choose **New case** on the start page. The case starts with one goal, G1, and
the cursor in its **Description**. Type the claim:

> The kettle's surface stays below 90 °C when the kettle boils dry.

The text is in the diagram once you leave the field, or press **Ctrl+Enter**
(**⌘Enter** on a Mac).

A goal is one claim that a reader could judge true or false. "The kettle is
safe" is not one: it does not say what safe means, or when.

![A new case with one goal, G1, selected in the diagram, and its description being written in Element Properties on the right](../images/first-case/1-claim.png)

## 2. Say how you will argue it

With G1 selected, choose **Element ▸ Add Strategy**, or right-click G1 and
choose **Add Strategy**. The new strategy, S1, is selected. Click its
**Description** and type:

> Argument over the two devices that cut the heating: the
> thermostat and the thermal fuse

A strategy says how the goals below it support the goal above.

## 3. Add a goal, and its evidence

1. With S1 selected, choose **Element ▸ Add Goal**. Click the new goal's
   **Description** and type:

    > The thermostat keeps the surface below 90 °C when the kettle boils dry.

2. With that goal, G2, selected, choose **Element ▸ Add Solution**. Click its
   **Description** and type what the evidence is:

    > Boil-dry test report KT-04, table 2

3. Under **Evidence**, give the report's **Location**, such as
   `reports/KT-04.pdf`, and its **Version**, such as `1.2`. A reader can then
   find the report you meant.

## 4. Leave a gap on purpose

1. Select S1 again, in the diagram or in the Argument Navigator. Choose
   **Element ▸ Add Goal**, click its **Description** and type:

    > The thermal fuse keeps the surface below 90 °C when the kettle boils dry
    > and the thermostat fails.

2. There is no evidence for this yet. Under **Support**, choose
   **Undeveloped**. The diamond under G3 tells every reader that the argument
   stops here for now.

![The finished argument: G1, supported by strategy S1 and the goals G2 and G3; G2 has a solution, and G3 has the undeveloped diamond](../images/first-case/2-argument.png)

## 5. See what is left

Choose **Overview**, above the diagram. It lists what is to be resolved, what
is not finished, and how much of the case has been reviewed against the
[Safety Case Core Guidelines](https://github.com/lasrod/safety-case-core-guidelines)
(SCCG). G3 is listed as a decided gap. Choose an element there to see it in
the diagram.

![The Overview of the case: nothing to resolve, one decided gap, and none of the five elements reviewed yet](../images/first-case/3-overview.png)

**Undo** is **Ctrl+Z**, or **⌘Z** on a Mac, and takes back one step at a time.

## 6. Save it

Choose **File ▸ Save**. The case is a `.sacm` file, in the open SACM 2.3
format. On the desktop you choose where it goes. A browser downloads it.
If you are in a browser, give the download a distinctive name and open it
in Assurance Forge before continuing. A new case has no recovery copy
until you open the file.

## Using the keyboard

With the default panels open, you can build the same case from the keyboard.

- **Start.** Tab to **New case** and press **Enter**. After typing each
  description, press **Ctrl+Enter** (**⌘Enter** on a Mac).
- **Add an element.** Press **F10** and use the left or right arrow to reach
  **Element**. Press **↓** to open the menu. Choose the command with the
  arrows and press **Enter**. The diagram now has focus. Press **Enter**
  again to reach the identifier, then Tab past the name to **Description**.
- **Record the evidence.** From the solution's description, Tab to
  **Location**, type the path and press **Enter**. Do the same for **Version**.
- **Return to S1.** Press **Shift+Tab** until you reach the diagram.
  Press **←** once to go from the solution to G2 and again to go to S1.
  Add the last goal. From its description, Tab to the **Support** choices
  and use the arrows to select **Undeveloped**.
- **Check and save.** Press **F10** and open **View**. In English, press
  **O** to reach **Overview**, then **Enter**. Press **Ctrl+S** (**⌘S**
  on a Mac) to save.

## Next

- **Have it reviewed.** [Connect your agent](quick-start.md#5-connect-your-agent),
  then choose **Ask an agent to review…** in the Overview. Each finding names
  the guideline it is about, and you decide on each.
- **Look at a larger case.** Close this one and choose **Explore an example**
  on the start page: the safety case of a made-up braking system, with
  modules and the evidence it cites.
- **See what a change to the product affects:**
  [When the product changes](what-changed.md).

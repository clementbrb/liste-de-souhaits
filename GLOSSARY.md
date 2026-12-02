# Christmas Wish List

A small family application where each **Member** keeps a **Wish list** of **Gifts** they would like, and other members mark the gifts they intend to buy so nobody offers the same gift twice. Sign-in is passwordless via a **Magic link**.

## Language

**Member**:
A person belonging to the family circle, identified by their e-mail address. Each **Member** owns exactly one **Wish list**.
_Avoid_: User, account, guest

**Admin**:
A **Member** allowed to manage other members (add, promote, remove).
_Avoid_: moderator, superuser

**Wish list**:
The ordered collection of **Gifts** a **Member** currently wants. Received gifts leave the list.
_Avoid_: profile, dashboard

**Gift**:
A single item a **Member** wants: name, optional description, link, price range, **Condition**, and **Desire level**.
_Avoid_: present, idea, product

**Desire level**:
How much a **Member** wants a **Gift**, from 1 (low) to 5 (must-have). Lists are sorted by it, highest first.
_Avoid_: priority, rating

**Condition**:
Whether a **Gift** should be new ("neuf") or second-hand is acceptable ("occasion"); empty means either is fine.
_Avoid_: state, quality

**Gift status**:
The lifecycle of a **Gift**: `available` → `purchased` → `received`. A `purchased` gift can go back to `available` if the **Purchaser** cancels.
_Avoid_: state, flag

**Purchase**:
The act of a **Member** marking another member's `available` **Gift** as `purchased`, recording who the **Purchaser** is and when. A member can never purchase their own gift.
_Avoid_: order, checkout, buy

**Purchaser**:
The **Member** who marked a **Gift** as `purchased`. Only the **Purchaser** can cancel the purchase; if the owner deletes a purchased gift, the **Purchaser** is notified.
_Avoid_: buyer, owner

**Received**:
The owner declaring they actually got a `purchased` **Gift**; the gift then disappears from every list.
_Avoid_: delivered, confirmed

**Magic link**:
A signed, expiring (30 minutes) URL sent by e-mail that signs a **Member** in without any password.
_Avoid_: token, password reset, OTP

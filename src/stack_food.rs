//! Horizon omits food overrides in lan/guest.rs (stack_to_network)
//! and skips raw FOOD in item_sync.rs (components_tag). Even single player
//! uses this connection. Ask the integrated server for just the visible slots.
use std::sync::{Mutex, OnceLock};

use mod_api::{
    ClientHost, ComponentId, Hand, Host, ItemPlace, ItemResource, ItemStack, MenuRef, MenuSlotKind,
    PayloadCodec, PayloadId, PayloadRegistrar, PayloadSendError, PlayerRef, ServerHost, ToServer,
};

use crate::logic::{Food, can_consume, parse_food, slot_box_at};

const FOOD: &str = "minecraft:food";

/// An explicit patch (including removal) wins. Only an inherited component
/// can be supplied by the server or, without a matching reply, the prototype.
fn food_of(host: &dyn Host, stack: &ItemStack, server: Option<&SlotFood>) -> Option<Food> {
    let patch = stack.components().map(|c| c.as_nbt());
    if patch.is_some_and(|p| p.contains_key(&"!minecraft:food".into())) {
        return None;
    }
    let default;
    let food = match patch.and_then(|p| p.get(&FOOD.into())) {
        Some(tag) => tag,
        None => {
            if let Some(reply) = server
                && reply.count == stack.count() as i64
                && reply.item == stack.item().id(host)
            {
                return reply
                    .food
                    .filter(|f| f.saturation.is_finite() && f.regeneration.is_finite());
            }
            default = host.item_default_component(stack.item(), FOOD)?;
            &default
        }
    };
    // Consumable contributes effects only. A stick with food alone is food.
    let consumable =
        ItemResource::of(stack).value(host, &ComponentId::new("minecraft:consumable")?);
    parse_food(Some(food), consumable.as_ref())
}

// Keep the 1.1.5 query format. Menu indices are non-negative protocol shorts.
// The high bit identifies a player inventory index instead of a menu index.
const PLAYER_SLOT: u16 = 1 << 15;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Hover {
    position: (MenuRef, u16),
    target: u16,
}

impl Hover {
    fn current(host: &dyn ClientHost) -> Option<Self> {
        let position @ (menu, index) = hovered(host)?;
        // Slot roles are stable for a menu. Only fetch them on a new hover.
        if let Some(previous) = CLIENT.lock().ok()?.view.hovered
            && previous.position == position
        {
            return Some(previous);
        }
        let kind = menu
            .slot_kinds(host)
            .and_then(|kinds| kinds.get(usize::from(index)).copied());
        let target = match kind {
            Some(MenuSlotKind::Player(slot @ 0..=40)) => PLAYER_SLOT | slot as u16,
            Some(MenuSlotKind::Player(_)) => return None,
            // Keep the original menu lookup for storage and unclassified slots.
            _ if index < PLAYER_SLOT => index,
            _ => return None,
        };
        Some(Self { position, target })
    }
}

#[derive(PayloadCodec)]
struct Request {
    generation: i32,
    main: Option<u8>,
    off: bool,
    hovered: Option<u16>,
}

#[derive(Clone, PayloadCodec)]
struct SlotFood {
    item: String,
    count: i64,
    food: Option<Food>,
}

impl SlotFood {
    fn read(host: &dyn Host, stack: &ItemStack) -> Option<Self> {
        let food = food_of(host, stack, None);
        if food.is_none()
            && !stack
                .components()
                .is_some_and(|c| c.as_nbt().contains_key(&"!minecraft:food".into()))
        {
            return None;
        }
        Some(Self {
            item: stack.item().id(host),
            count: stack.count().into(),
            food,
        })
    }
}

#[derive(Default, PayloadCodec)]
struct Reply {
    generation: i32,
    main: Option<SlotFood>,
    off: Option<SlotFood>,
    hovered: Option<SlotFood>,
}

/// Never accept a player identity or a stack from the request.
fn answer(host: &mut dyn ServerHost, player: PlayerRef, request: Request) -> Reply {
    let hand = |host: &mut dyn ServerHost, hand| {
        let stack = ItemPlace::PlayerHand {
            player: player.uuid(),
            hand,
        }
        .stack(host)?;
        SlotFood::read(host, &stack)
    };
    let main = request.main.and_then(|slot| {
        (player.selected_slot(host)? == usize::from(slot)).then_some(())?;
        hand(host, Hand::Main)
    });
    let hovered = request.hovered.and_then(|slot| {
        // The payload sender is the acting player. Read the player's slots
        // directly, like the hands, instead of asking for their container menu.
        if slot & PLAYER_SLOT != 0 {
            let slot = match slot & !PLAYER_SLOT {
                n @ 0..=35 => i32::from(n),
                n @ 36..=39 => 100 + i32::from(n - 36),
                40 => -106,
                _ => return None,
            };
            let stack = ItemPlace::PlayerSlot {
                player: player.uuid(),
                slot,
            }
            .stack(host)?;
            return SlotFood::read(host, &stack);
        }
        let menu = player.container_menu(host)?;
        let slot = usize::from(slot);
        if slot >= menu.slot_count(host)? {
            return None;
        }
        let stack = menu.slot(host, slot)??;
        SlotFood::read(host, &stack)
    });
    Reply {
        generation: request.generation,
        main,
        off: if request.off {
            hand(host, Hand::Off)
        } else {
            None
        },
        hovered,
    }
}

static REQUEST: OnceLock<ToServer<Request>> = OnceLock::new();

pub fn register(view: &mut PayloadRegistrar<'_>) {
    let replies =
        view.play_to_client_typed::<Reply>(PayloadId("appleskin:stack_food".into()), |reply, _| {
            if let Ok(mut client) = CLIENT.lock() {
                client.receive(reply);
            }
            Ok(())
        });
    let requests = view.play_to_server_typed::<Request>(
        PayloadId("appleskin:query_food".into()),
        move |request, context| {
            if let Ok(player) = context.player()
                && let Ok(host) = context.server_host()
            {
                let reply = answer(host, player, request);
                let _ = replies.reply(context, &reply);
            }
            Ok(())
        },
    );
    let _ = REQUEST.set(requests);
}

#[derive(Default, PartialEq, Eq)]
struct View {
    main: Option<u8>,
    off: bool,
    hovered: Option<Hover>,
}

#[derive(Default)]
struct Client {
    view: View,
    generation: i32,
    age: u8,
    idle: u8,
    unsupported: bool,
    reply: Reply,
}

impl Client {
    fn update(&mut self, view: View) -> Option<Request> {
        if self.view != view {
            if self.view.main != view.main {
                self.reply.main = None;
            }
            if self.view.off != view.off {
                self.reply.off = None;
            }
            if self.view.hovered != view.hovered {
                self.reply.hovered = None;
            }
            self.view = view;
            self.generation = self.generation.wrapping_add(1);
            self.age = 0;
        }
        if self.unsupported || self.view == View::default() {
            return None;
        }
        // A change in NBT alone need not fire player_inventory_changed.
        // Refresh every four ticks, even for the same item id and count.
        let send = self.age == 0;
        self.age = (self.age + 1) % 4;
        self.idle = self.idle.saturating_add(1);
        if self.idle > 20 {
            self.reply = Reply::default();
            self.idle = 0;
        }
        send.then_some(Request {
            generation: self.generation,
            main: self.view.main,
            off: self.view.off,
            hovered: self.view.hovered.map(|hover| hover.target),
        })
    }

    fn receive(&mut self, reply: Reply) {
        if reply.generation == self.generation {
            self.idle = 0;
            self.reply = reply;
        }
    }
}

static CLIENT: std::sync::LazyLock<Mutex<Client>> = std::sync::LazyLock::new(Mutex::default);

pub fn reset() {
    if let Ok(mut client) = CLIENT.lock() {
        *client = Client::default();
    }
}

/// The slot under the pointer, as `(menu, menu slot index)`.
///
/// The inventory and container screens answer through `screen_menu` and their own hit test.
/// `screen_menu` excludes the creative screen and `hovered_slot` answers only for the survival
/// inventory, so on the creative screen the player's container menu handle, the game's slot
/// boxes and the GUI pointer give the slot: the selected tab's inventory and hotbar slots, or
/// the hotbar row of an item tab. The catalog grid is not a menu slot and gives none; its stacks
/// are client-side and carry their own components.
fn hovered(host: &dyn ClientHost) -> Option<(MenuRef, u16)> {
    if let Some(menu) = host.screen_menu() {
        return Some((menu, menu.hovered_slot(host)?.try_into().ok()?));
    }
    let menu = host.local_player()?.container_menu(host)?;
    let boxes = menu.slot_boxes(host)?;
    let index = slot_box_at(&boxes, host.cursor())?;
    Some((menu, u16::try_from(index).ok()?))
}

pub fn tick(
    host: &mut dyn ClientHost,
    player: PlayerRef,
    level: i32,
    hud: bool,
    offhand: bool,
    tooltip: bool,
) -> Option<Food> {
    let main = hud.then(|| host.local_held_stack(Hand::Main)).flatten();
    let off = (hud && offhand)
        .then(|| host.local_held_stack(Hand::Off))
        .flatten();
    let view = View {
        main: main
            .as_ref()
            .and_then(|_| player.selected_slot(host)?.try_into().ok()),
        off: off.is_some(),
        hovered: tooltip.then(|| Hover::current(host)).flatten(),
    };
    let (request, main_food, off_food) = {
        let mut client = CLIENT.lock().ok()?;
        let request = client.update(view);
        (request, client.reply.main.clone(), client.reply.off.clone())
    };
    if let (Some(token), Some(request)) = (REQUEST.get(), request)
        && let Err(PayloadSendError::UnsupportedPeer(_)) = token.send(host, &request)
        && let Ok(mut client) = CLIENT.lock()
    {
        client.unsupported = true;
    }
    let edible =
        |stack: &ItemStack, reply| food_of(host, stack, reply).filter(|f| can_consume(level, f));
    main.as_ref()
        .and_then(|s| edible(s, main_food.as_ref()))
        .or_else(|| edible(off.as_ref()?, off_food.as_ref()))
}

pub fn tooltip(host: &dyn ClientHost, stack: &ItemStack) -> Option<Food> {
    let cached = CLIENT
        .lock()
        .ok()
        .and_then(|c| Some((c.view.hovered?.position, c.reply.hovered.clone()?)));
    let reply = cached.filter(|&((menu, index), _)| {
        hovered(host) == Some((menu, index))
            && menu.slot(host, usize::from(index)).flatten().as_ref() == Some(stack)
    });
    food_of(host, stack, reply.as_ref().map(|(_, food)| food))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::{hunger_icon_range, saturation_gained, saturation_icon_range};
    use mod_api::prelude::{
        ClientInputClientHost, ItemsHost, KeysBackend, MenusBackend, MenusClientBackend,
        MenusClientHost, PlayersBackend, PlayersClientBackend, ServicesServerHost,
    };
    use mod_api::{Identifier, Tag, decode_payload, encode_payload, testing::FakeHost};

    fn component(nutrition: i32, saturation: f32, always: bool) -> Tag {
        Tag::compound([
            ("nutrition", Tag::Int(nutrition)),
            ("saturation", Tag::Float(saturation.to_bits())),
            ("can_always_eat", Tag::Byte(always.into())),
        ])
    }

    fn fixture() -> (FakeHost, ItemStack, ItemStack) {
        let mut host = FakeHost::new();
        let apple = Identifier::parse("minecraft:apple").unwrap();
        let stick = Identifier::parse("minecraft:stick").unwrap();
        host.registries
            .resolve_items([
                apple.clone(),
                stick.clone(),
                Identifier::parse("minecraft:cookie").unwrap(),
            ])
            .unwrap();
        host.registries
            .item_component("minecraft:apple", FOOD, component(4, 2.4, false));
        host.registries
            .item_component("minecraft:cookie", FOOD, component(2, 0.4, false));
        let apple = ItemStack::of(host.item_key(&apple).unwrap());
        let stick = ItemStack::of(host.item_key(&stick).unwrap());
        (host, apple, stick)
    }

    fn patch(mut stack: ItemStack, food: Tag) -> ItemStack {
        stack.set_components([(FOOD.into(), food)].into()).unwrap();
        stack
    }

    #[test]
    fn vanilla_prototype_only_applies_when_inherited() {
        let (host, mut apple, stick) = fixture();
        let f = food_of(&host, &apple, None).unwrap();
        assert_eq!((f.nutrition, f.saturation), (4, 2.4));
        assert_eq!(food_of(&host, &stick, None), None);
        let vanilla = SlotFood::read(&host, &apple);
        apple
            .set_components([("!minecraft:food".into(), Tag::Compound(Default::default()))].into())
            .unwrap();
        assert_eq!(food_of(&host, &apple, vanilla.as_ref()), None);
    }

    #[test]
    fn patched_apple_beats_both_prototype_and_old_reply() {
        let (host, apple, _) = fixture();
        let old = SlotFood::read(&host, &apple);
        let apple = patch(apple, component(9, 18.0, false));
        let f = food_of(&host, &apple, old.as_ref()).unwrap();
        assert_eq!((f.nutrition, f.saturation), (9, 18.0));
        assert_eq!(hunger_icon_range(12, f.nutrition), Some((6, 10, 20)));
        assert_eq!(saturation_gained(12, 0.0, &f), 18.0);
        assert!(!can_consume(20, &f));
    }

    #[test]
    fn stick_with_food_works_with_or_without_consumable() {
        let (host, _, stick) = fixture();
        let mut stick = patch(stick, component(5, 20.0, true));
        let f = food_of(&host, &stick, None).unwrap();
        assert!(can_consume(20, &f));
        assert_eq!((f.nutrition, f.saturation), (5, 20.0));
        stick
            .set_components(
                [
                    (FOOD.into(), component(5, 20.0, true)),
                    (
                        "minecraft:consumable".into(),
                        Tag::Compound(Default::default()),
                    ),
                ]
                .into(),
            )
            .unwrap();
        assert_eq!(food_of(&host, &stick, None), Some(f));
    }

    #[test]
    fn zero_saturation_does_not_inherit_apple_saturation() {
        let (host, apple, _) = fixture();
        let apple = patch(apple, component(1, 0.0, false));
        let f = food_of(&host, &apple, None).unwrap();
        assert_eq!((f.nutrition, f.saturation), (1, 0.0));
        assert_eq!(saturation_gained(12, 1.0, &f), 0.0);
    }

    #[test]
    fn extreme_components_bound_both_previews() {
        let (host, apple, _) = fixture();
        let apple = patch(apple, component(i32::MAX, f32::MAX, true));
        let f = food_of(&host, &apple, None).unwrap();
        assert_eq!(hunger_icon_range(12, f.nutrition), Some((6, 10, 20)));
        let gain = saturation_gained(12, 0.0, &f);
        assert_eq!(saturation_icon_range(0.0, gain), Some((0, 10, 20.0)));
        assert!(crate::hunger_row(&f).is_some());
        let _ = crate::saturation_row(&f);
    }

    fn round_trip<T: PayloadCodec>(value: &T) -> T {
        decode_payload(&encode_payload(value, 4096).unwrap()).unwrap()
    }

    #[test]
    fn integrated_server_recovers_both_hands_after_network_loses_food() {
        let (mut host, apple, stick) = fixture();
        let slots = &mut host.players.join(42, 1, host.level.level()).slots;
        slots.insert(0, patch(apple.clone(), component(9, 18.0, false)));
        slots.insert(-106, patch(stick.clone(), component(2, 0.0, true)));
        let player = host.players().server_players()[0];
        let mut client = Client::default();
        let request = client
            .update(View {
                main: Some(0),
                off: true,
                hovered: None,
            })
            .unwrap();
        let reply = answer(&mut host, player, round_trip(&request));
        client.receive(round_trip(&reply));
        let f = food_of(&host, &apple, client.reply.main.as_ref()).unwrap();
        assert_eq!((f.nutrition, f.saturation), (9, 18.0));
        let off = food_of(&host, &stick, client.reply.off.as_ref()).unwrap();
        assert_eq!((off.nutrition, off.saturation, off.always), (2, 0.0, true));
        assert_eq!(food_of(&host, &stick, client.reply.main.as_ref()), None);
        // A delayed packet for another apple in the previous slot must not leak.
        client.update(View {
            main: Some(1),
            off: true,
            hovered: None,
        });
        client.receive(reply);
        assert_eq!(
            food_of(&host, &apple, client.reply.main.as_ref())
                .unwrap()
                .nutrition,
            4
        );
    }

    // FakeHost has inventory storage but no menu. Give the client a menu
    // with unpatched stacks, leaving the server with only the acting player.
    struct InventoryScreen {
        server: FakeHost,
        player: PlayerRef,
        menu: MenuRef,
        index: usize,
        stack: ItemStack,
        /// The creative screen: no `screen_menu`, no `hovered_slot`, only slot boxes and a cursor.
        creative: bool,
        boxes: Vec<Option<[f32; 4]>>,
        cursor: [f32; 2],
    }

    impl Host for InventoryScreen {
        fn backend(&self) -> Option<mod_api::BackendRef<'_>> {
            use mod_api::__private::game::BackendRefOf;
            Some(mod_api::BackendRef::of(self))
        }
    }
    mod_api::impl_host_areas!(InventoryScreen, except(items));
    impl ItemsHost for InventoryScreen {
        fn item_default_component(&self, item: mod_api::ItemKey, id: &str) -> Option<Tag> {
            self.server.item_default_component(item, id)
        }
    }
    impl ClientHost for InventoryScreen {}
    mod_api::impl_client_host_areas!(InventoryScreen, except(menus, client_input));
    impl MenusClientHost for InventoryScreen {
        fn local_player(&self) -> Option<PlayerRef> {
            Some(self.player)
        }
        fn screen_menu(&self) -> Option<MenuRef> {
            (!self.creative).then_some(self.menu)
        }
    }
    impl ClientInputClientHost for InventoryScreen {
        fn cursor(&self) -> [f32; 2] {
            self.cursor
        }
    }
    impl mod_api::Backend for InventoryScreen {}
    mod_api::impl_backend_areas!(InventoryScreen, except(keys, menus, players));
    impl PlayersBackend for InventoryScreen {
        fn player_container_menu(&self, player: PlayerRef) -> Option<MenuRef> {
            (player.uuid() == self.player.uuid()).then_some(self.menu)
        }
    }
    impl PlayersClientBackend for InventoryScreen {}
    impl KeysBackend for InventoryScreen {
        fn item_key_id(&self, item: mod_api::ItemKey) -> String {
            item.id(&self.server)
        }
    }
    impl MenusBackend for InventoryScreen {
        fn menu_slot(&self, menu: MenuRef, slot: usize) -> Option<Option<ItemStack>> {
            (menu == self.menu && slot == self.index).then(|| Some(self.stack.clone()))
        }
    }
    impl MenusClientBackend for InventoryScreen {
        fn menu_slot_boxes(&self, menu: MenuRef) -> Option<Vec<Option<[f32; 4]>>> {
            (self.creative && menu == self.menu).then(|| self.boxes.clone())
        }
        fn menu_hovered_slot(&self, menu: MenuRef) -> Option<usize> {
            // The game answers only for the survival inventory screen.
            (!self.creative && menu == self.menu).then_some(self.index)
        }
        fn menu_slot_kinds(&self, _: MenuRef) -> Option<Vec<MenuSlotKind>> {
            let mut kinds = vec![MenuSlotKind::Other; 46];
            kinds[5] = MenuSlotKind::Player(39);
            kinds[6] = MenuSlotKind::Player(38);
            kinds[7] = MenuSlotKind::Player(37);
            kinds[8] = MenuSlotKind::Player(36);
            kinds[36] = MenuSlotKind::Player(0);
            kinds[44] = MenuSlotKind::Player(8);
            kinds[12] = MenuSlotKind::Player(12);
            kinds[13] = MenuSlotKind::Player(13);
            kinds[45] = MenuSlotKind::Player(40);
            Some(kinds)
        }
    }

    // The hook and the payload callback share these globals in the game.
    static TOOLTIP_TEST: Mutex<()> = Mutex::new(());

    #[test]
    fn hovered_stack_survives_the_client_server_round_trip_without_a_server_menu() {
        let _guard = TOOLTIP_TEST.lock().unwrap();
        reset();
        let (mut server, apple, stick) = fixture();
        let cookie = ItemStack::of(
            server
                .item_key(&Identifier::parse("minecraft:cookie").unwrap())
                .unwrap(),
        );
        server.players.acting = Some(42);
        let slots = &mut server.players.join(42, 1, server.level.level()).slots;
        slots.insert(0, patch(apple.clone(), component(9, 18.0, false)));
        slots.insert(8, apple.clone());
        slots.insert(12, patch(stick.clone(), component(5, 0.0, false)));
        slots.insert(13, patch(cookie.clone(), component(2, 1.0, false)));
        slots.insert(-106, patch(apple.clone(), component(7, 3.5, true)));
        let player = server.players().acting_player().unwrap();
        let mut screen = InventoryScreen {
            server,
            player,
            menu: mod_api::__private::game::menu_ref(player, 0, 1),
            index: 36,
            stack: apple.clone(),
            creative: false,
            boxes: Vec::new(),
            cursor: [0.0, 0.0],
        };
        let mut delayed = None;
        for (index, stack, expected) in [
            (36, apple.clone(), ["+9", "+18"]),
            (44, apple.clone(), ["+4", "+2.4"]),
            (12, stick, ["+5", "+0"]),
            (13, cookie, ["+2", "+1"]),
            (45, apple, ["+7", "+3.5"]),
        ] {
            screen.index = index;
            screen.stack = stack;
            if index == 44 {
                // Before the next tick the two client apples look identical.
                // The previous hover's +9/+18 must not follow the pointer.
                assert_numbers(&tooltip_lines(&screen, &screen.stack, true), expected);
            }
            let hovered = Hover::current(&screen);
            let request = CLIENT
                .lock()
                .unwrap()
                .update(View {
                    main: Some(0),
                    off: true,
                    hovered,
                })
                .unwrap();
            let reply = answer(&mut screen.server, player, round_trip(&request));
            assert!(reply.hovered.is_some());
            CLIENT.lock().unwrap().receive(round_trip(&reply));
            if let Some(old) = delayed.take() {
                CLIENT.lock().unwrap().receive(old);
            }
            assert_numbers(&tooltip_lines(&screen, &screen.stack, true), expected);
            if index == 36 {
                let icons = tooltip_lines(&screen, &screen.stack, false);
                assert_eq!(icons.len(), 2);
                assert_eq!(icons[0].0.children.len(), 5);
                assert_eq!(icons[1].0.children.len(), 9);
            }
            delayed = Some(reply);
        }
        reset();
    }

    #[test]
    fn creative_screen_finds_the_hovered_inventory_slot_through_the_players_menu() {
        let _guard = TOOLTIP_TEST.lock().unwrap();
        reset();
        let (mut server, apple, stick) = fixture();
        let cookie = ItemStack::of(
            server
                .item_key(&Identifier::parse("minecraft:cookie").unwrap())
                .unwrap(),
        );
        server.players.acting = Some(42);
        let slots = &mut server.players.join(42, 1, server.level.level()).slots;
        slots.insert(0, patch(apple.clone(), component(9, 18.0, false)));
        slots.insert(12, patch(stick.clone(), component(3, 2.0, true)));
        slots.insert(13, apple.clone());
        slots.insert(-106, patch(cookie.clone(), component(2, 1.0, false)));
        slots.insert(103, patch(apple.clone(), component(5, 1.0, false)));
        let player = server.players().acting_player().unwrap();
        // The creative inventory tab: armour 5..=8, main 9..=35, hotbar 36..=44, offhand 45.
        // The client stacks carry no food component; the server stacks above do.
        let column = |row: usize| [10.0, 20.0 + row as f32 * 18.0, 16.0, 16.0];
        let mut boxes = vec![None; 46];
        boxes[5] = Some(column(2));
        boxes[12] = Some(column(0));
        boxes[13] = Some([28.0, 20.0, 16.0, 16.0]);
        boxes[36] = Some(column(4));
        boxes[45] = Some([28.0, 104.0, 16.0, 16.0]);
        let mut screen = InventoryScreen {
            server,
            player,
            menu: mod_api::__private::game::menu_ref(player, 0, 1),
            index: 12,
            stack: stick.clone(),
            creative: true,
            boxes,
            cursor: [12.0, 22.0],
        };
        // The survival entry points answer nothing on the creative screen.
        assert_eq!(screen.screen_menu(), None);
        assert_eq!(screen.menu.hovered_slot(&screen), None);
        let mut delayed = None;
        for (index, stack, cursor, target, expected) in [
            (36, apple.clone(), [12.0, 94.0], PLAYER_SLOT, ["+9", "+18"]),
            (13, apple.clone(), [30.0, 22.0], PLAYER_SLOT | 13, ["+4", "+2.4"]),
            (12, stick.clone(), [12.0, 22.0], PLAYER_SLOT | 12, ["+3", "+2"]),
            (45, cookie.clone(), [30.0, 106.0], PLAYER_SLOT | 40, ["+2", "+1"]),
            (5, apple.clone(), [12.0, 58.0], PLAYER_SLOT | 39, ["+5", "+1"]),
        ] {
            screen.index = index;
            screen.stack = stack;
            screen.cursor = cursor;
            // Before the reply the creative screen shows the vanilla prototype (and nothing
            // for the food stick): the 1.1.6 limit.
            match index {
                36 | 13 | 5 => {
                    assert_numbers(&tooltip_lines(&screen, &screen.stack, true), ["+4", "+2.4"])
                }
                45 => assert_numbers(&tooltip_lines(&screen, &screen.stack, true), ["+2", "+0.4"]),
                _ => assert!(tooltip_lines(&screen, &screen.stack, true).is_empty()),
            }
            let hovered = Hover::current(&screen).expect("the creative tab slot is hovered");
            assert_eq!((hovered.position.1, hovered.target), (index as u16, target));
            let request = CLIENT
                .lock()
                .unwrap()
                .update(View {
                    main: None,
                    off: false,
                    hovered: Some(hovered),
                })
                .unwrap();
            assert_eq!(request.hovered, Some(target));
            let reply = answer(&mut screen.server, player, round_trip(&request));
            assert!(reply.hovered.is_some(), "slot {index}");
            CLIENT.lock().unwrap().receive(round_trip(&reply));
            if let Some(old) = delayed.take() {
                CLIENT.lock().unwrap().receive(old);
            }
            assert_numbers(&tooltip_lines(&screen, &screen.stack, true), expected);
            delayed = Some(reply);
        }
        // The catalog grid is not a menu slot: the pointer finds nothing there, and a stack
        // carrying its own components shows them without any server reply.
        screen.cursor = [200.0, 200.0];
        assert!(Hover::current(&screen).is_none());
        let patched = patch(apple.clone(), component(9, 18.0, false));
        assert_numbers(&tooltip_lines(&screen, &patched, true), ["+9", "+18"]);
        // One pixel past a slot's margin finds no slot either.
        screen.cursor = [8.9, 22.0];
        assert!(Hover::current(&screen).is_none());
        reset();
    }

    #[test]
    fn rejects_out_of_range_player_slots() {
        let (mut server, _, _) = fixture();
        server.players.join(42, 1, server.level.level());
        let player = server.players().server_players()[0];
        for slot in [41, 100, 255, 32767] {
            let request = Request {
                generation: 1,
                main: None,
                off: false,
                hovered: Some(PLAYER_SLOT | slot),
            };
            assert!(answer(&mut server, player, request).hovered.is_none());
        }
    }

    fn tooltip_lines(
        host: &dyn ClientHost,
        stack: &ItemStack,
        numbers: bool,
    ) -> Vec<(mod_api::Text, u32)> {
        use mod_api::{Hooks, ItemTooltipEvent, TooltipDisplay};
        *crate::SETTINGS.lock().unwrap() = Some(crate::Settings {
            enable_mod: true,
            tooltip_always: true,
            numbers,
            ..Default::default()
        });
        let mut lines = Vec::new();
        crate::Mod.item_tooltip(
            host,
            &mut ItemTooltipEvent {
                player: 42,
                player_entity_id: 1,
                stack,
                display: &TooltipDisplay::for_stack(stack),
                advanced: false,
                creative: false,
                lines: &mut lines,
            },
        );
        crate::forget_settings();
        lines
    }

    fn assert_numbers(lines: &[(mod_api::Text, u32)], expected: [&str; 2]) {
        use mod_api::text::TextContent;
        assert_eq!(lines.len(), 4);
        for (line, value) in lines[2..].iter().zip(expected) {
            let TextContent::Translatable { arguments, .. } = &line.0.content else {
                panic!("expected a numeric tooltip line");
            };
            assert_eq!(arguments[0].plain(), value);
        }
    }

    #[test]
    fn tooltip_hook_shows_patched_icons_and_optional_numbers() {
        let _guard = TOOLTIP_TEST.lock().unwrap();
        let (host, apple, _) = fixture();
        let stack = patch(apple, component(9, 18.0, false));
        let icons = tooltip_lines(&host, &stack, false);
        assert_eq!(icons.len(), 2);
        assert_eq!(icons[0].0.children.len(), 5);
        assert_eq!(icons[1].0.children.len(), 9);
        assert_numbers(&tooltip_lines(&host, &stack, true), ["+9", "+18"]);
    }

    fn numeric_values(lines: &[(mod_api::Text, u32)]) -> Vec<String> {
        use mod_api::text::TextContent;
        lines
            .iter()
            .filter_map(|(line, _)| {
                let TextContent::Translatable { arguments, .. } = &line.content else {
                    return None;
                };
                Some(arguments[0].plain().to_string())
            })
            .collect()
    }

    fn sprites(line: &mod_api::Text) -> Vec<String> {
        use mod_api::text::{TextContent, TextObject};
        fn walk(text: &mod_api::Text, out: &mut Vec<String>) {
            if let TextContent::Object(TextObject::Atlas { sprite, .. }) = &text.content {
                out.push(sprite.clone());
            }
            for child in &text.children {
                walk(child, out);
            }
        }
        let mut out = Vec::new();
        walk(line, &mut out);
        out
    }

    #[test]
    fn tooltip_hook_prints_signed_values_for_negative_and_mixed_food() {
        let _guard = TOOLTIP_TEST.lock().unwrap();
        let (host, apple, _) = fixture();
        reset();
        // Food -2, saturation -1: an outline drumstick, a red saturation icon and both signs.
        let loss = patch(apple.clone(), component(-2, -1.0, false));
        let icons = tooltip_lines(&host, &loss, false);
        assert_eq!(icons.len(), 2, "hunger and saturation rows");
        assert_eq!(sprites(&icons[0].0), ["appleskin:gui/tooltip_hunger_outline"]);
        assert_eq!(sprites(&icons[1].0), ["appleskin:gui/saturation_loss_1"]);
        let lines = tooltip_lines(&host, &loss, true);
        assert_eq!(lines.len(), 4, "two icon rows and two numbers");
        assert_eq!(numeric_values(&lines), ["-2", "-1"]);
        // Positive hunger with negative saturation keeps the drumstick row and picks the red row.
        let mixed = patch(apple.clone(), component(4, -1.0, false));
        let icons = tooltip_lines(&host, &mixed, false);
        assert_eq!(icons.len(), 2);
        assert_eq!(sprites(&icons[0].0), ["hud/food_full", "hud/food_full"]);
        assert_eq!(sprites(&icons[1].0), ["appleskin:gui/saturation_loss_1"]);
        let lines = tooltip_lines(&host, &mixed, true);
        assert_eq!(lines.len(), 4, "hunger icons, saturation icons and two numbers");
        assert_eq!(numeric_values(&lines), ["+4", "-1"]);
        // Negative hunger with positive saturation: the loss drumstick and the gold saturation row.
        let mixed = patch(apple.clone(), component(-2, 1.0, false));
        let icons = tooltip_lines(&host, &mixed, false);
        assert_eq!(icons.len(), 2);
        assert_eq!(sprites(&icons[0].0), ["appleskin:gui/tooltip_hunger_outline"]);
        assert_eq!(sprites(&icons[1].0), ["appleskin:gui/saturation_gain_1"]);
        let lines = tooltip_lines(&host, &mixed, true);
        assert_eq!(lines.len(), 4);
        assert_eq!(numeric_values(&lines), ["-2", "+1"]);
        // Zero hunger with negative saturation: no drumstick row, two red icons (quarter + full).
        let sat_only = patch(apple.clone(), component(0, -2.4, false));
        let icons = tooltip_lines(&host, &sat_only, false);
        assert_eq!(icons.len(), 1, "saturation row only");
        assert_eq!(
            sprites(&icons[0].0),
            ["appleskin:gui/saturation_loss_0", "appleskin:gui/saturation_loss_3"]
        );
        let lines = tooltip_lines(&host, &sat_only, true);
        assert_eq!(lines.len(), 3, "saturation icons and two numbers");
        assert_eq!(numeric_values(&lines), ["+0", "-2.4"]);
        // A tiny negative saturation has a red quarter icon and keeps its loss sign as -0.
        let tiny = patch(apple.clone(), component(4, -0.004, false));
        let icons = tooltip_lines(&host, &tiny, false);
        assert_eq!(sprites(&icons[1].0), ["appleskin:gui/saturation_loss_0"]);
        assert_eq!(numeric_values(&tooltip_lines(&host, &tiny, true)), ["+4", "-0"]);
        // Past ten icons: one outline drumstick and a negative note, never a positive one.
        let huge_loss = patch(apple.clone(), component(-30, -30.0, false));
        let icons = tooltip_lines(&host, &huge_loss, false);
        assert_eq!(icons.len(), 2);
        assert_eq!(sprites(&icons[0].0), ["appleskin:gui/tooltip_hunger_outline"]);
        assert_eq!(icons[0].0.plain(), " x-15");
        assert_eq!(sprites(&icons[1].0), ["appleskin:gui/saturation_loss_3"]);
        assert_eq!(icons[1].0.plain(), " x-15");
        assert_eq!(
            numeric_values(&tooltip_lines(&host, &huge_loss, true)),
            ["-30", "-30"]
        );
        reset();
    }

    #[test]
    fn creative_screen_shows_negative_food_values_from_the_server() {
        let _guard = TOOLTIP_TEST.lock().unwrap();
        reset();
        let (mut server, apple, _) = fixture();
        server.players.acting = Some(42);
        let slots = &mut server.players.join(42, 1, server.level.level()).slots;
        slots.insert(12, patch(apple.clone(), component(-2, -1.0, false)));
        let player = server.players().acting_player().unwrap();
        let mut boxes = vec![None; 46];
        boxes[12] = Some([10.0, 20.0, 16.0, 16.0]);
        let mut screen = InventoryScreen {
            server,
            player,
            menu: mod_api::__private::game::menu_ref(player, 0, 1),
            index: 12,
            stack: apple.clone(),
            creative: true,
            boxes,
            cursor: [12.0, 22.0],
        };
        // Before the reply the client stack has no food component and reads the prototype.
        assert_eq!(numeric_values(&tooltip_lines(&screen, &screen.stack, true)), ["+4", "+2.4"]);
        let hovered = Hover::current(&screen).expect("the creative inventory slot is hovered");
        assert_eq!((hovered.position.1, hovered.target), (12, PLAYER_SLOT | 12));
        let request = CLIENT
            .lock()
            .unwrap()
            .update(View {
                main: None,
                off: false,
                hovered: Some(hovered),
            })
            .unwrap();
        let reply = answer(&mut screen.server, player, round_trip(&request));
        assert!(reply.hovered.is_some());
        CLIENT.lock().unwrap().receive(round_trip(&reply));
        let icons = tooltip_lines(&screen, &screen.stack, false);
        assert_eq!(icons.len(), 2);
        assert_eq!(sprites(&icons[0].0), ["appleskin:gui/tooltip_hunger_outline"]);
        assert_eq!(sprites(&icons[1].0), ["appleskin:gui/saturation_loss_1"]);
        assert_eq!(
            numeric_values(&tooltip_lines(&screen, &screen.stack, true)),
            ["-2", "-1"]
        );
        reset();
    }

    #[test]
    fn unchanged_slot_refreshes_and_expires_if_replies_stop() {
        let (host, apple, _) = fixture();
        let mut client = Client::default();
        let view = || View {
            main: Some(0),
            ..View::default()
        };
        let first = client.update(view()).unwrap();
        client.receive(Reply {
            generation: first.generation,
            main: SlotFood::read(&host, &patch(apple, component(9, 18.0, false))),
            ..Default::default()
        });
        for tick in 1..=21 {
            assert_eq!(client.update(view()).is_some(), tick % 4 == 0);
            assert_eq!(client.reply.main.is_some(), tick <= 20);
        }
    }
}

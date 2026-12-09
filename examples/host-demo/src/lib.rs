// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A small app that embeds a view the way a host app does: it loads the view, gives it data
//! through its [`Host`], answers the view's `approve` call, hears what the view's actions
//! did, reloads the data they changed, and switches between light and dark.
//!
//! `cargo run -p views-host-demo` opens it in a window; `tests/smoke.rs` drives it headless.

use std::{cell::RefCell, collections::BTreeMap, rc::Rc};

use ui::{
    AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement, ParentElement,
    Render, SharedString, Styled, Subscription, Window,
    component::{
        Sizable,
        button::{Button, ButtonVariants},
        h_flex, v_flex,
    },
    div,
};
use views_gpui::{
    Appearance, Effect, Host, HostError, Limits, MemoryStore, Value, ViewEvent, ViewPane,
    appearance, set_appearance, style,
};

/// The view this app shows.
pub const VIEW: &str = include_str!("orders.view");

/// One order waiting for approval.
#[derive(Clone, Debug, PartialEq)]
pub struct Order {
    pub id: String,
    pub customer: String,
    pub total: f64,
}

/// The app's side of the view: its orders, and what the view asked of it. Everything not
/// granted here (queries, opening links, images, dialogs) is denied by the default methods.
#[derive(Debug, Default)]
pub struct OrdersHost {
    orders: RefCell<Vec<Order>>,
    approved: RefCell<Vec<String>>,
}

impl OrdersHost {
    pub fn with_orders(orders: Vec<Order>) -> OrdersHost {
        OrdersHost {
            orders: RefCell::new(orders),
            approved: RefCell::new(Vec::new()),
        }
    }

    /// A few orders to start with.
    pub fn sample() -> OrdersHost {
        let order = |id: &str, customer: &str, total: f64| Order {
            id: id.into(),
            customer: customer.into(),
            total,
        };
        OrdersHost::with_orders(vec![
            order("A-1001", "Northwind", 1250.0),
            order("A-1002", "Blue Harbor", 480.0),
            order("A-1003", "Juniper & Co", 2310.0),
        ])
    }

    /// An order arrives from elsewhere in the app.
    pub fn add(&self, order: Order) {
        self.orders.borrow_mut().push(order);
    }

    /// The orders still open.
    pub fn open(&self) -> Vec<Order> {
        self.orders.borrow().clone()
    }

    /// The orders the view approved, oldest first.
    pub fn approved(&self) -> Vec<String> {
        self.approved.borrow().clone()
    }

    fn orders_value(&self) -> Value {
        Value::list(
            self.orders
                .borrow()
                .iter()
                .map(|o| {
                    let mut m = BTreeMap::new();
                    m.insert("id".to_string(), Value::str(&o.id));
                    m.insert("customer".to_string(), Value::str(&o.customer));
                    m.insert("total".to_string(), Value::Num(o.total));
                    Value::map(m)
                })
                .collect(),
        )
    }
}

impl Host for OrdersHost {
    fn data(&self, name: &str) -> Result<Value, HostError> {
        match name {
            "orders" => Ok(self.orders_value()),
            _ => Err(HostError::Denied(format!("data '{name}'"))),
        }
    }

    fn call(&self, name: &str, args: &Value) -> Result<Value, HostError> {
        if name != "approve" {
            return Err(HostError::Denied(format!("function '{name}'")));
        }
        let id = args.field("id").to_text();
        let mut orders = self.orders.borrow_mut();
        let Some(at) = orders.iter().position(|o| o.id == id) else {
            return Err(HostError::Failed(format!("no open order {id}")));
        };
        orders.remove(at);
        self.approved.borrow_mut().push(id);
        Ok(Value::Bool(true))
    }

    fn notify(&self, _text: &str) -> Result<(), HostError> {
        Ok(())
    }
}

/// The app's window: a toolbar of its own, the view, and a line about the last action.
pub struct DemoApp {
    host: Rc<OrdersHost>,
    pane: Entity<ViewPane>,
    /// What the view's actions did, newest last, as the app logs them.
    log: Vec<String>,
    next: u32,
    /// The window's own focus, held while no control has it, so Tab has a place to start.
    focus: FocusHandle,
    _sub: Subscription,
}

impl DemoApp {
    pub fn new(host: Rc<OrdersHost>, cx: &mut Context<Self>) -> DemoApp {
        let pane = cx.new(|_| {
            ViewPane::with_host(VIEW, host.clone(), MemoryStore::handle(), Limits::default())
        });
        let sub = cx.subscribe(&pane, |this: &mut DemoApp, pane, event, cx| {
            let ViewEvent::Acted(effects) = event else {
                return;
            };
            for effect in effects {
                if let Effect::Host {
                    request,
                    ok,
                    message,
                } = effect
                {
                    this.log.push(match message {
                        Some(m) => format!("{request}: {m}"),
                        None => format!("{request}: {}", if *ok { "done" } else { "refused" }),
                    });
                    // The call changed the app's orders: the view shows them again.
                    if *ok && request.starts_with("call ") {
                        pane.update(cx, |p, cx| p.reload_data(Some("orders"), cx));
                    }
                }
            }
            cx.notify();
        });
        DemoApp {
            host,
            pane,
            log: Vec::new(),
            next: 2001,
            focus: cx.focus_handle(),
            _sub: sub,
        }
    }

    pub fn pane(&self) -> &Entity<ViewPane> {
        &self.pane
    }

    pub fn host(&self) -> &Rc<OrdersHost> {
        &self.host
    }

    pub fn log(&self) -> &[String] {
        &self.log
    }

    /// The status line under the view: the last action and the view's problems.
    pub fn status(&self, problems: usize) -> String {
        let problems = match problems {
            1 => "1 problem".to_string(),
            n => format!("{n} problems"),
        };
        match self.log.last() {
            Some(last) => format!("{last} · {problems}"),
            None => format!("No actions yet · {problems}"),
        }
    }

    /// An order arrives: the app tells the view its data changed.
    pub fn new_order(&mut self, cx: &mut Context<Self>) {
        self.host.add(Order {
            id: format!("B-{}", self.next),
            customer: "Walk-in".into(),
            total: 99.0,
        });
        self.next += 1;
        self.pane
            .update(cx, |p, cx| p.reload_data(Some("orders"), cx));
        cx.notify();
    }

    /// Light to dark and back, for every view in the app.
    pub fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        let next = match appearance(cx) {
            Appearance::Light => Appearance::Dark,
            Appearance::Dark => Appearance::Light,
        };
        set_appearance(next, cx);
        cx.notify();
    }
}

impl Render for DemoApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Tab moves the focus only from somewhere inside the window: with nothing focused,
        // as at the start or after the focused row went away, the app's root takes it.
        if window.focused(cx).is_none() {
            self.focus.focus(window, cx);
        }
        let t = style::tokens(cx);
        let problems = self.pane.read(cx).diagnostics().len();
        let dark = appearance(cx) == Appearance::Dark;
        let toolbar = h_flex()
            .gap(style::step(2))
            .p(style::step(2))
            .border_b(style::hairline())
            .border_color(t.border)
            .child(div().px(style::step(2)).child("Orders app"))
            .child(div().flex_1())
            .child(
                Button::new("new-order")
                    .small()
                    .ghost()
                    .label("New order")
                    .on_click(cx.listener(|this, _, _, cx| this.new_order(cx))),
            )
            .child(
                Button::new("theme")
                    .small()
                    .ghost()
                    .label(if dark { "Light" } else { "Dark" })
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_theme(cx))),
            );
        let status = self.status(problems);
        v_flex()
            .track_focus(&self.focus)
            .size_full()
            .bg(t.background)
            .text_color(t.foreground)
            .child(toolbar)
            .child(div().flex_1().overflow_hidden().child(self.pane.clone()))
            .child(
                div()
                    .p(style::step(2))
                    .border_t(style::hairline())
                    .border_color(t.border)
                    .text_color(t.muted_foreground)
                    .child(SharedString::from(status)),
            )
    }
}

use multimap::MultiMap;

type BagSpec<'a> = (&'a str, &'a str);

type ColorRules<'a> = MultiMap<BagSpec<'a>, (usize, BagSpec<'a>)>;

fn parse<'a>(input: &'a str) -> ColorRules<'a> {
    let mut map = MultiMap::new();

    for line in input.lines() {
        let mut words = line.split(' ');

        let key = (words.next().unwrap(), words.next().unwrap());

        let bags = words.next().unwrap();
        if bags != "bags" {
            panic!("expected 'bags', found '{}'", bags);
        }

        let contain = words.next().unwrap();
        if contain != "contain" {
            panic!("expected 'contain', found '{}'", contain);
        }

        let mut vec: Vec<(usize, BagSpec<'a>)> = Vec::new();

        loop {
            let num = words.next().expect("expected 'no' or bag count");
            if num == "no" {
                break;
            }

            let count: usize = num.parse().expect("expected a numeric bag count");

            let value = (
                words.next().expect("color 1"),
                words.next().expect("color 2"),
            );

            vec.push((count, value));

            let bag = words.next().expect("expected 'bag(s)'");

            if bag.ends_with('.') {
                break;
            }
        }

        for value in vec {
            map.insert(key, value);
        }
    }

    map
}

fn bag_contains<'a>(bags: &ColorRules<'a>, root_bag: &BagSpec<'a>, needle: &BagSpec<'a>) -> bool {
    bags.get_vec(root_bag)
        .unwrap_or(&Default::default())
        .iter()
        .any(|&(_, color)| color == *needle || bag_contains(&bags, &color, needle))
}

pub fn main() {
    let bags = parse(include_str!("../input.txt"));
    let needle = ("shiny", "gold");

    let c = bags
        .keys()
        .copied()
        .filter(|&key| key != needle)
        .filter(|&key| bag_contains(&bags, &key, &needle))
        .count();

    println!("{c}");
}

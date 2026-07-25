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

fn count_bags<'a>(bags: &ColorRules<'a>, root_bag: &BagSpec<'a>) -> usize {
    fn count_bags_inner<'a>(bags: &ColorRules<'a>, root_bag: &BagSpec<'a>) -> usize {
        let mut sum = 1;
        if let Some(child_bags) = bags.get_vec(root_bag) {
            for &(count, bag) in child_bags {
                let child_count = count_bags_inner(bags, &bag);
                sum += count * child_count.max(1);
            }
        }
        sum
    }

    count_bags_inner(bags, root_bag) - 1
}

pub fn main() {
    let bags = parse(include_str!("../input.txt"));
    let sol = count_bags(&bags, &("shiny", "gold"));
    println!("{sol}");
}
